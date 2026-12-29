//! What a screen reader gets of the window (UI Automation): the window, and in it one flat list of the scene's spots.
//! Windows asks from any thread, so the answers come out of a copy; what is pressed goes back as a message.
#![allow(non_upper_case_globals)] // Windows' own names, in patterns
use crate::op::{Rect, Role};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::*;

/// To the window: press (`LPARAM` 0) or focus (1) the node with the number in `WPARAM`.
pub const DO: u32 = WM_APP + 3;

#[derive(Clone, PartialEq)]
pub struct Node {
    /// Stays the same as long as the spot is there.
    pub id: i32,
    pub r: Rect,
    pub role: Role,
    pub name: String,
    pub on: bool,
    pub off: bool,
}

struct Tree {
    hwnd: isize,
    nodes: Vec<Node>,
    focus: Option<i32>,
    scale: f32,
}

static ASKED: AtomicBool = AtomicBool::new(false);
static TREE: Mutex<Tree> = Mutex::new(Tree { hwnd: 0, nodes: Vec::new(), focus: None, scale: 1.0 });

fn tree() -> MutexGuard<'static, Tree> {
    TREE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Until then nothing is built.
pub fn asked() -> bool {
    ASKED.load(Relaxed)
}

/// If a WM_GETOBJECT asks for this, and not for something older.
pub fn wants(l: LPARAM) -> bool {
    let yes = l.0 as i32 == UiaRootObjectId;
    if yes {
        ASKED.store(true, Relaxed);
    }
    yes
}
pub fn answer(hwnd: HWND, w: WPARAM, l: LPARAM) -> LRESULT {
    let root: IRawElementProviderSimple = Root.into();
    unsafe { UiaReturnRawElementProvider(hwnd, w, l, &root) }
}
/// Windows lets go of everything it holds of this window.
pub fn end(hwnd: HWND) {
    unsafe { UiaReturnRawElementProvider(hwnd, WPARAM(0), LPARAM(0), None) };
}

/// The new state of the window, and the events for what is different. Never called while the window's own state is borrowed: Windows may ask back at once.
pub fn tell(hwnd: HWND, nodes: Vec<Node>, focus: Option<i32>, scale: f32) {
    let new = Tree { hwnd: hwnd.0 as isize, nodes: nodes.clone(), focus, scale };
    let old = std::mem::replace(&mut *tree(), new);
    if !unsafe { UiaClientsAreListening() }.as_bool() {
        return;
    }
    // An event that does not get through is no reason to stop.
    unsafe {
        if !old.nodes.iter().map(|n| n.id).eq(nodes.iter().map(|n| n.id)) {
            let root: IRawElementProviderSimple = Root.into();
            let _ = UiaRaiseStructureChangedEvent(
                &root,
                StructureChangeType_ChildrenInvalidated,
                std::ptr::null_mut(),
                0,
            );
        }
        for (i, n) in nodes.iter().enumerate() {
            let same = |o: &&Node| o.id == n.id;
            let Some(o) = old.nodes.get(i).filter(same).or_else(|| old.nodes.iter().find(same))
            else {
                continue;
            };
            let item = || IRawElementProviderSimple::from(Item(n.id));
            let change = |what, was: VARIANT, is: VARIANT| {
                let _ = UiaRaiseAutomationPropertyChangedEvent(&item(), what, &was, &is);
            };
            if o.name != n.name {
                change(UIA_NamePropertyId, (&*o.name).into(), (&*n.name).into());
            }
            if o.off != n.off {
                change(UIA_IsEnabledPropertyId, (!o.off).into(), (!n.off).into());
            }
            if o.on != n.on {
                change(UIA_SelectionItemIsSelectedPropertyId, o.on.into(), n.on.into());
                if n.on {
                    let _ =
                        UiaRaiseAutomationEvent(&item(), UIA_SelectionItem_ElementSelectedEventId);
                }
            }
        }
        if let Some(id) = focus.filter(|_| focus != old.focus) {
            let item: IRawElementProviderSimple = Item(id).into();
            let _ = UiaRaiseAutomationEvent(&item, UIA_AutomationFocusChangedEventId);
        }
    }
}

fn gone() -> Error {
    HRESULT(UIA_E_ELEMENTNOTAVAILABLE as i32).into()
}
fn cannot() -> Error {
    HRESULT(UIA_E_INVALIDOPERATION as i32).into()
}
// `Error::empty()` is how `windows` says "worked, and the answer is nothing".

/// Where the window's inside begins on the screen, in pixels.
fn corner(hwnd: isize) -> (f64, f64) {
    let mut p = POINT::default();
    let _ = unsafe { ClientToScreen(HWND(hwnd as _), &mut p) };
    (p.x as f64, p.y as f64)
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot
)]
struct Root;

impl IRawElementProviderSimple_Impl for Root_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider)
    }
    fn GetPatternProvider(&self, _: UIA_PATTERN_ID) -> Result<IUnknown> {
        Err(Error::empty())
    }
    /// Name and kind come from the window itself.
    fn GetPropertyValue(&self, _: UIA_PROPERTY_ID) -> Result<VARIANT> {
        Ok(VARIANT::default())
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        let hwnd = tree().hwnd;
        unsafe { UiaHostProviderFromHwnd(HWND(hwnd as _)) }
    }
}

impl IRawElementProviderFragment_Impl for Root_Impl {
    fn Navigate(&self, to: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let t = tree();
        let n = match to {
            NavigateDirection_FirstChild => t.nodes.first(),
            NavigateDirection_LastChild => t.nodes.last(),
            _ => None,
        };
        n.map(|n| Item(n.id).into()).ok_or(Error::empty())
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        Ok(UiaRect::default())
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        Ok(())
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(Root.into())
    }
}

impl IRawElementProviderFragmentRoot_Impl for Root_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let t = tree();
        let (left, top) = corner(t.hwnd);
        let at = ((x - left) as f32 / t.scale, (y - top) as f32 / t.scale);
        let n = t.nodes.iter().rev().find(|n| n.r.has(at));
        n.map(|n| Item(n.id).into()).ok_or(Error::empty())
    }
    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        tree().focus.map(|id| Item(id).into()).ok_or(Error::empty())
    }
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IInvokeProvider,
    ISelectionItemProvider
)]
struct Item(i32);

impl Item {
    fn node(&self) -> Result<Node> {
        tree().nodes.iter().find(|n| n.id == self.0).cloned().ok_or_else(gone)
    }
    /// Asks the window to do it and does not wait, as Windows wants it.
    fn ask(&self, focus: bool) -> Result<()> {
        if self.node()?.off {
            return Err(HRESULT(UIA_E_ELEMENTNOTENABLED as i32).into());
        }
        let hwnd = tree().hwnd;
        let what = (WPARAM(self.0 as usize), LPARAM(focus as isize));
        unsafe { PostMessageW(Some(HWND(hwnd as _)), DO, what.0, what.1) }
    }
}
fn can_press(n: &Node) -> bool {
    n.role != Role::Text
}
/// A button only while it is the chosen one of several.
fn can_choose(n: &Node) -> bool {
    matches!(n.role, Role::Tab | Role::Row) || n.on
}

impl IRawElementProviderSimple_Impl for Item_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider)
    }
    fn GetPatternProvider(&self, what: UIA_PATTERN_ID) -> Result<IUnknown> {
        let n = self.node()?;
        match what {
            UIA_InvokePatternId if can_press(&n) => Ok(IInvokeProvider::from(Item(self.0)).cast()?),
            UIA_SelectionItemPatternId if can_choose(&n) => {
                Ok(ISelectionItemProvider::from(Item(self.0)).cast()?)
            }
            _ => Err(Error::empty()),
        }
    }
    fn GetPropertyValue(&self, what: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let n = self.node()?;
        Ok(match what {
            UIA_NamePropertyId => (&*n.name).into(),
            UIA_ControlTypePropertyId => match n.role {
                Role::Button => UIA_ButtonControlTypeId,
                Role::Tab => UIA_TabItemControlTypeId,
                Role::Row => UIA_ListItemControlTypeId,
                Role::Text => UIA_TextControlTypeId,
            }
            .0
            .into(),
            UIA_IsEnabledPropertyId => (!n.off).into(),
            UIA_IsKeyboardFocusablePropertyId => (can_press(&n) && !n.off).into(),
            UIA_HasKeyboardFocusPropertyId => (tree().focus == Some(n.id)).into(),
            UIA_IsOffscreenPropertyId => (n.r.w <= 0.0 || n.r.h <= 0.0).into(),
            _ => VARIANT::default(),
        })
    }
    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        Err(Error::empty())
    }
}

impl IRawElementProviderFragment_Impl for Item_Impl {
    fn Navigate(&self, to: NavigateDirection) -> Result<IRawElementProviderFragment> {
        if to == NavigateDirection_Parent {
            return Ok(Root.into());
        }
        let t = tree();
        let i = t.nodes.iter().position(|n| n.id == self.0).ok_or_else(gone)?;
        let n = match to {
            NavigateDirection_NextSibling => t.nodes.get(i + 1),
            NavigateDirection_PreviousSibling => i.checked_sub(1).and_then(|i| t.nodes.get(i)),
            _ => None,
        };
        n.map(|n| Item(n.id).into()).ok_or(Error::empty())
    }
    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        unsafe {
            let all = SafeArrayCreateVector(VT_I4, 0, 2);
            if all.is_null() {
                return Err(E_OUTOFMEMORY.into());
            }
            for (i, v) in [(0, UiaAppendRuntimeId as i32), (1, self.0)] {
                SafeArrayPutElement(all, &i, (&raw const v).cast())?;
            }
            Ok(all)
        }
    }
    fn BoundingRectangle(&self) -> Result<UiaRect> {
        let n = self.node()?;
        if n.r.w <= 0.0 || n.r.h <= 0.0 {
            return Ok(UiaRect::default());
        }
        let (hwnd, scale) = {
            let t = tree();
            (t.hwnd, t.scale as f64)
        };
        let (left, top) = corner(hwnd);
        Ok(UiaRect {
            left: left + n.r.x as f64 * scale,
            top: top + n.r.y as f64 * scale,
            width: n.r.w as f64 * scale,
            height: n.r.h as f64 * scale,
        })
    }
    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }
    fn SetFocus(&self) -> Result<()> {
        if can_press(&self.node()?) { self.ask(true) } else { Err(cannot()) }
    }
    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(Root.into())
    }
}

impl IInvokeProvider_Impl for Item_Impl {
    fn Invoke(&self) -> Result<()> {
        self.ask(false)
    }
}

impl ISelectionItemProvider_Impl for Item_Impl {
    fn Select(&self) -> Result<()> {
        if self.node()?.on { Ok(()) } else { self.ask(false) }
    }
    fn AddToSelection(&self) -> Result<()> {
        Err(cannot())
    }
    fn RemoveFromSelection(&self) -> Result<()> {
        Err(cannot())
    }
    fn IsSelected(&self) -> Result<BOOL> {
        Ok(self.node()?.on.into())
    }
    fn SelectionContainer(&self) -> Result<IRawElementProviderSimple> {
        Err(Error::empty())
    }
}
