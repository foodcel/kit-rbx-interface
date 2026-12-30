//! The window, and how it is drawn: Direct2D draws, Direct3D the Town (world.rs), DirectWrite sets the text, WIC reads and writes the pictures.
use crate::aloud;
use crate::data::{self, Data, Reader, Watch};
use crate::film::{Film, Pixels};
use crate::line::Line;
use crate::op::*;
use crate::pick::{self, Mark, Piece, pieces};
use crate::view::*;
use crate::world::{Stage, device};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::io::Read;
use std::mem::ManuallyDrop;
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11DeviceContext};
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::{
    CreateMutexW, DETACHED_PROCESS, GetCurrentProcess, GetStartupInfoW, OpenProcess,
    PROCESS_NAME_WIN32, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    STARTF_USESHOWWINDOW, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::System::Time::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;
use windows_numerics::{Matrix3x2, Vector2};

const NEW_DATA: u32 = WM_APP;
const NEW_PICTURE: u32 = WM_APP + 1;
/// `kit` has answered to a stop. (`WM_APP` + 3 is `aloud::DO`.)
const STOPPED: u32 = WM_APP + 2;
/// What `live` says of its switch.
const GUARD: u32 = WM_APP + 4;
/// A film has a new picture; `WPARAM` is its program.
const FILMED: u32 = WM_APP + 5;
/// `rbx` takes a picture every 2 s, but none while a job measures: without a new one there is no film. (A newer `rbx` says so itself.)
const FRESH: i64 = 6000;
/// The timers: the scene changes by itself, and look again if anything of the window can be seen.
const AGAIN: usize = 1;
const LOOK: usize = 2;
/// DESIGN.md's bg and on, and the size of the first start.
const BG: u32 = 0xff1a1a1a;
const ON: u32 = 0xff404040;
pub const SIZE: (f32, f32) = (1180.0, 820.0);
const LEAST: (i32, i32) = (480, 480);
/// So long he has not touched the window before that of a new kit takes its place.
const REST: i64 = 600_000;
/// Names the window that such a one replaces, as `<window>:<process>`.
const INSTEAD: &str = "KIT_INSTEAD";
const CLASS: PCWSTR = w!("studio-kit");
const NAME: PCWSTR = w!("kit & rbx interface");
/// `BG` as GDI has it: 0x00BBGGRR.
const DARK: COLORREF = COLORREF((BG & 0xff) << 16 | (BG & 0xff00) | (BG >> 16 & 0xff));

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
/// Local time minus world time in ms, as of now: a clock change moves the hours of the whole graph.
pub fn zone() -> i64 {
    let mut z = TIME_ZONE_INFORMATION::default();
    let summer = unsafe { GetTimeZoneInformation(&mut z) } == 2;
    -60_000 * (z.Bias + if summer { z.DaylightBias } else { z.StandardBias }) as i64
}

// ---- Text

/// What a text was set with: font, wrapped, to the right, width and height as bits.
type Look = (Type, bool, bool, u32, u32);

/// Texts that are set already. A full `new` becomes `old`, and what is still used comes back from there: what is on the screen is never set twice.
#[derive(Default)]
struct Memory {
    new: HashMap<String, Vec<(Look, IDWriteTextLayout)>>,
    old: HashMap<String, Vec<(Look, IDWriteTextLayout)>>,
    count: usize,
}

struct Font {
    format: IDWriteTextFormat,
    line: f32,
    /// Above and below the base line, in points.
    up: f32,
    down: f32,
}

struct Fonts {
    write: IDWriteFactory,
    /// One for each `Type`, in its order.
    all: Vec<Font>,
    memory: RefCell<Memory>,
}

impl Fonts {
    fn new() -> Result<Self> {
        unsafe {
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut known = None;
            write.GetSystemFontCollection(&mut known, false)?;
            let known = known.ok_or(E_FAIL)?;
            let mut all = Vec::new();
            // Windows 11 has the first name, Windows 10 the second.
            for (names, bold, size, line) in [
                (["Segoe UI Variable Text", "Segoe UI"], false, 12.0, 16.0),
                (["Segoe UI Variable Text", "Segoe UI"], true, 12.0, 16.0),
                (["Segoe UI Variable Text", "Segoe UI"], false, 14.0, 20.0),
                (["Segoe UI Variable Text", "Segoe UI"], true, 14.0, 20.0),
                (["Segoe UI Variable Display", "Segoe UI"], true, 24.0, 32.0),
                (["Cascadia Mono", "Consolas"], false, 12.0, 16.0),
            ] {
                let weight =
                    if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
                let there = names.into_iter().find_map(|name| {
                    let (mut i, mut yes) = (0, BOOL(0));
                    known.FindFamilyName(&HSTRING::from(name), &mut i, &mut yes).ok()?;
                    yes.as_bool().then_some((name, i))
                });
                let (name, i) = there.unwrap_or((names[1], 0));
                let mut m = DWRITE_FONT_METRICS::default();
                known
                    .GetFontFamily(i)?
                    .GetFirstMatchingFont(
                        weight,
                        DWRITE_FONT_STRETCH_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                    )?
                    .GetMetrics(&mut m);
                let points = |units: u16| units as f32 * size / m.designUnitsPerEm.max(1) as f32;
                let format = write.CreateTextFormat(
                    &HSTRING::from(name),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!("en-us"),
                )?;
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let dots = write.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        ..Default::default()
                    },
                    &dots,
                )?;
                all.push(Font { format, line, up: points(m.ascent), down: points(m.descent) });
            }
            let fonts = Fonts { write, all, memory: Default::default() };
            fonts.fit(1.0)?;
            Ok(fonts)
        }
    }

    /// Puts the base line where a browser has it at this scale: the letters' height in whole pixels, in the middle of the line, half a pixel up.
    fn fit(&self, scale: f32) -> Result<()> {
        for f in &self.all {
            let (up, down) = ((f.up * scale).round(), (f.down * scale).round());
            let base = (((f.line * scale - up - down) / 2.0).floor() + up) / scale;
            unsafe {
                f.format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, f.line, base)?;
            }
        }
        *self.memory.borrow_mut() = Memory::default();
        Ok(())
    }

    fn set(&self, text: &str, look: Look) -> Result<IDWriteTextLayout> {
        let known = |all: &mut HashMap<String, Vec<(Look, IDWriteTextLayout)>>| {
            all.get(text)?.iter().find(|t| t.0 == look).map(|t| t.1.clone())
        };
        let mut m = self.memory.borrow_mut();
        if let Some(t) = known(&mut m.new) {
            return Ok(t);
        }
        let t = match known(&mut m.old) {
            Some(t) => t,
            None => self.make(text, look)?,
        };
        if m.count >= 2000 {
            (m.old, m.count) = (std::mem::take(&mut m.new), 0);
        }
        m.count += 1;
        m.new.entry(text.into()).or_default().push((look, t.clone()));
        Ok(t)
    }

    fn make(&self, text: &str, (font, wrap, right, w, h): Look) -> Result<IDWriteTextLayout> {
        // One line stays one, also with a line break in it.
        let units: Vec<u16> =
            text.encode_utf16().map(|u| if !wrap && u < 32 { 32 } else { u }).collect();
        unsafe {
            let format = &self.all[font as usize].format;
            let t = self.write.CreateTextLayout(
                &units,
                format,
                f32::from_bits(w),
                f32::from_bits(h),
            )?;
            if wrap {
                t.SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK)?;
            }
            if right {
                t.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING)?;
            }
            Ok(t)
        }
    }

    /// The text as it is drawn, and its place: one line in the middle of `r`, or from the top as many as fit.
    fn lay(&self, p: &Piece) -> Option<(IDWriteTextLayout, Rect)> {
        let (r, line) = (p.r, self.all[p.font as usize].line);
        // Also false for what is no number.
        if !(r.w > 0.0 && r.h > 0.0) {
            return None;
        }
        let box_ = if p.wrap {
            Rect { h: ((r.h + 0.5) / line).floor().max(1.0) * line, ..r }
        } else {
            Rect { y: r.y + (r.h - line) / 2.0, h: line, ..r }
        };
        let look = (p.font, p.wrap, p.right, r.w.to_bits(), box_.h.to_bits());
        Some((self.set(p.text, look).ok()?, box_))
    }

    fn metrics(&self, text: &str, look: Look) -> DWRITE_TEXT_METRICS {
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = self.set(text, look).and_then(|t| unsafe { t.GetMetrics(&mut m) });
        m
    }

    /// The place in a text that is nearest to `at`; `inside`: the letter under it, for the double click.
    fn mark(&self, p: &Piece, at: (f32, f32), inside: bool) -> usize {
        let Some((t, r)) = self.lay(p) else { return 0 };
        let (mut after, mut on) = (BOOL(0), BOOL(0));
        let mut m = DWRITE_HIT_TEST_METRICS::default();
        let _ = unsafe { t.HitTestPoint(at.0 - r.x, at.1 - r.y, &mut after, &mut on, &mut m) };
        (m.textPosition + if after.as_bool() && !inside { m.length } else { 0 }) as usize
    }
}

/// Where the letters `from` to `to` stand, one place for each line and direction.
fn places(t: &IDWriteTextLayout, from: usize, to: usize) -> Vec<DWRITE_HIT_TEST_METRICS> {
    let mut m = vec![DWRITE_HIT_TEST_METRICS::default(); 32];
    let (at, long, mut n) = (from as u32, to.saturating_sub(from) as u32, 0);
    unsafe {
        let mut done = t.HitTestTextRange(at, long, 0.0, 0.0, Some(&mut m), &mut n);
        if n as usize > m.len() {
            m.resize(n as usize, Default::default());
            done = t.HitTestTextRange(at, long, 0.0, 0.0, Some(&mut m), &mut n);
        }
        m.truncate(if done.is_ok() { n as usize } else { 0 });
    }
    m
}

const ENDLESS: f32 = 1_000_000.0;
impl Measure for Fonts {
    fn wide(&self, text: &str, font: Type) -> f32 {
        let line = self.all[font as usize].line;
        let m = self.metrics(text, (font, false, false, ENDLESS.to_bits(), line.to_bits()));
        // A little more, or the rounding of a sum cuts the text off in its own width.
        m.widthIncludingTrailingWhitespace + 0.1
    }
    fn high(&self, text: &str, font: Type, w: f32) -> f32 {
        if !(w > 0.0) {
            return 0.0;
        }
        let m = self.metrics(text, (font, true, false, w.to_bits(), ENDLESS.to_bits()));
        m.lineCount as f32 * self.all[font as usize].line
    }
}

// ---- Pictures

/// A job may put its pictures anywhere on this PC, never on another one: Windows would send that one a sign-in. And its first bytes and its size say the same as its name.
fn is_picture(path: &Path) -> bool {
    let here = matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)));
    let kind = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let mut head = [0; 3];
    here && ["jpg", "jpeg", "png"].contains(&&*kind)
        && std::fs::File::open(path).is_ok_and(|mut f| {
            f.metadata().is_ok_and(|m| m.is_file() && m.len() <= 40 << 20)
                && f.read_exact(&mut head).is_ok()
                && (head == [0xff, 0xd8, 0xff] || head == *b"\x89PN")
        })
}

fn imaging() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn read_picture((path, _, w, h, whole): &Wanted) -> Result<Pixels> {
    let path = std::path::absolute(path).map_err(|_| Error::from(E_INVALIDARG))?;
    if !is_picture(&path) {
        return Err(Error::new(E_INVALIDARG, "no picture on this PC"));
    }
    let wic = imaging()?;
    let path = HSTRING::from(path.as_path());
    let file = unsafe {
        wic.CreateDecoderFromFilename(&path, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?
    };
    decode(&wic, &file, *w, *h, *whole)
}

/// A picture as small as it is shown, still covering `w` x `h`: the files are up to 4,000 pixels wide. `whole`: all of it fits in there, and
/// it is not made larger than it is, for drawing does that better.
fn decode(
    wic: &IWICImagingFactory,
    file: &IWICBitmapDecoder,
    w: u32,
    h: u32,
    whole: bool,
) -> Result<Pixels> {
    unsafe {
        let frame = file.GetFrame(0)?;
        let (mut fw, mut fh) = (0, 0);
        frame.GetSize(&mut fw, &mut fh)?;
        let (across, down) = (w as f64 / fw.max(1) as f64, h as f64 / fh.max(1) as f64);
        let scale = if whole { across.min(down).min(1.0) } else { across.max(down) };
        let part = |v: u32| ((v as f64 * scale).round() as u32).max(1);
        let (w, h) = (part(fw), part(fh));
        // A strip one pixel high would become endless.
        if w as u64 * h as u64 > 64 << 20 {
            return Err(E_INVALIDARG.into());
        }
        // First the format, then the size: a scaled picture with a palette would be wrong.
        let plain = wic.CreateFormatConverter()?;
        plain.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let small = wic.CreateBitmapScaler()?;
        small.Initialize(&plain, w, h, WICBitmapInterpolationModeFant)?;
        let mut bgra = vec![0; w as usize * h as usize * 4];
        small.CopyPixels(std::ptr::null(), w * 4, &mut bgra)?;
        Ok(Pixels { w, h, bgra })
    }
}

/// File, when it was made, width and height on the screen, and if all of it is seen there.
type Wanted = (PathBuf, i64, u32, u32, bool);

// ---- Drawing

fn frect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }
}
fn rounded(r: Rect, round: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT { rect: frect(r), radiusX: round, radiusY: round }
}
fn color(c: u32) -> D2D1_COLOR_F {
    let part = |shift: u32| (c >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: part(24) }
}
/// For Windows' high contrast: light text white, dark text (it stands on a bright button) black.
fn loud(c: u32) -> u32 {
    let light = (c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255);
    c & 0xff00_0000 | if light >= 1280 { 0xff_ffff } else { 0 }
}
fn vector(p: &(f32, f32)) -> Vector2 {
    Vector2 { x: p.0, y: p.1 }
}
/// `k` times as large, then moved.
fn moved(k: f32, x: f32, y: f32) -> Matrix3x2 {
    Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: x, m32: y }
}
const FORMAT: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
    format: DXGI_FORMAT_B8G8R8A8_UNORM,
    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
};

/// What is open while a scene is drawn, and for `Fade` where things stood before, and how strong.
enum Open {
    Clip,
    Fade((f32, f32), f32),
}
/// Until a picture has been read: what was drawn last (the number) of the same file, in another size or what it held before.
/// Nothing from before the one it lies on, `under`: rbx writes two files in turns, and the place would step back in time.
fn stands_in<'a>(
    have: impl Iterator<Item = (&'a Wanted, u64)>,
    key: &Wanted,
    under: i64,
) -> Option<Wanted> {
    let same = have.filter(|(k, _)| k.0 == key.0 && *k != key && k.1 > under);
    same.max_by_key(|k| k.1).map(|k| k.0.clone())
}

/// So long a new picture comes over the one before.
const COMES: Duration = Duration::from_millis(140);

/// What belongs to one graphics device: made again when the device is lost.
struct Canvas {
    on: ID2D1RenderTarget,
    /// The same, for what only this one can do.
    page: ID2D1DeviceContext,
    card: (ID3D11Device, ID3D11DeviceContext),
    /// While the Town is open: what draws it, and its picture.
    town: Option<(Stage, Option<ID2D1Bitmap1>)>,
    make: ID2D1Factory,
    brush: ID2D1SolidColorBrush,
    /// With the number of the drawing that last showed it, and since when a new one comes.
    pictures: HashMap<Wanted, (ID2D1Bitmap, u64, Option<Instant>)>,
    /// The newest picture of each film, when it came, and the drawing that last showed it.
    films: HashMap<u32, (ID2D1Bitmap, i64, u64)>,
    /// One of them is still coming.
    comes: bool,
    turn: u64,
    scale: f32,
    /// Windows' high contrast is on.
    plain: bool,
}

impl Canvas {
    fn new(d2d: &ID2D1Factory1, scale: f32) -> Result<Self> {
        let card = device()?;
        let page = unsafe {
            let on = d2d.CreateDevice(&card.0.cast::<IDXGIDevice>()?)?;
            on.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?
        };
        unsafe { page.SetDpi(96.0 * scale, 96.0 * scale) };
        let on: ID2D1RenderTarget = page.cast()?;
        let (brush, make) =
            unsafe { (on.CreateSolidColorBrush(&color(!0), None)?, on.GetFactory()?) };
        let (pictures, films, plain) = (HashMap::new(), HashMap::new(), high_contrast());
        let (comes, turn, town) = (false, 0, None);
        Ok(Canvas { on, page, card, town, make, brush, pictures, films, comes, turn, scale, plain })
    }

    /// How a picture is made that lies on the graphics card. The window lets nothing shine through it: only so its text gets the display's smoothing.
    fn sort(&self, alpha: D2D1_ALPHA_MODE, how: D2D1_BITMAP_OPTIONS) -> D2D1_BITMAP_PROPERTIES1 {
        D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { alphaMode: alpha, ..FORMAT },
            dpiX: 96.0 * self.scale,
            dpiY: 96.0 * self.scale,
            bitmapOptions: how,
            colorContext: ManuallyDrop::new(None),
        }
    }
    /// Draws the Town into its picture. Without one its place stays the colour of the sea.
    fn see(&mut self, w: &World) -> Result<()> {
        let px = |v: f32| ((v * self.scale).round() as u32).max(1);
        let size = (px(w.r.w), px(w.r.h));
        if self.town.is_none() {
            self.town = Some((Stage::new(&self.card.0, &self.card.1)?, None));
        }
        let how = self.sort(D2D1_ALPHA_MODE_IGNORE, D2D1_BITMAP_OPTIONS_NONE);
        let Some((stage, picture)) = &mut self.town else { return Ok(()) };
        let (map, new) = stage.draw(w, size)?;
        if new {
            *picture = None; // or the old one stays when the next line fails
        }
        if picture.is_none() {
            let map: IDXGISurface = map.cast()?;
            *picture = Some(unsafe { self.page.CreateBitmapFromDxgiSurface(&map, Some(&how))? });
        }
        Ok(())
    }

    fn bitmap(&self, p: &Pixels) -> Result<ID2D1Bitmap> {
        let dpi = 96.0 * self.scale;
        let how = D2D1_BITMAP_PROPERTIES { pixelFormat: FORMAT, dpiX: dpi, dpiY: dpi };
        let size = D2D_SIZE_U { width: p.w, height: p.h };
        unsafe { self.on.CreateBitmap(size, Some(p.bgra.as_ptr().cast()), p.w * 4, &how) }
    }

    fn film(&mut self, pid: u32, p: &Pixels) -> Result<()> {
        let had = self.films.get(&pid).map(|f| f.0.clone());
        let map = match had
            .filter(|m| unsafe { m.GetPixelSize() } == (D2D_SIZE_U { width: p.w, height: p.h }))
        {
            Some(m) => {
                unsafe { m.CopyFromMemory(None, p.bgra.as_ptr().cast(), p.w * 4)? };
                m
            }
            None => self.bitmap(p)?,
        };
        self.films.insert(pid, (map, now(), self.turn));
        Ok(())
    }

    /// `soft`: it comes softly, unless it is there already in another size.
    fn keep(&mut self, key: Wanted, p: &Pixels, soft: bool) -> Result<()> {
        let known = self.pictures.keys().any(|k| (&k.0, k.1) == (&key.0, key.1));
        if self.pictures.len() >= 32 {
            let turn = self.turn;
            self.pictures.retain(|_, p| p.1 == turn);
        }
        let map = self.bitmap(p)?;
        let since = (soft && !known).then(Instant::now);
        self.pictures.insert(key, (map, self.turn, since));
        Ok(())
    }

    fn snap(&self, v: f32) -> f32 {
        (v * self.scale).round() / self.scale
    }
    /// On whole pixels: sharp, and while it glides in step with the text on it.
    fn whole(&self, r: Rect) -> Rect {
        rect(self.snap(r.x), self.snap(r.y), self.snap(r.w), self.snap(r.h))
    }

    fn figure(&self, points: &[(f32, f32)], filled: bool) -> Result<ID2D1PathGeometry> {
        let all: Vec<_> = points.iter().map(vector).collect();
        unsafe {
            let path = self.make.CreatePathGeometry()?;
            let pen = path.Open()?;
            pen.SetFillMode(D2D1_FILL_MODE_WINDING);
            let (begin, end) = if filled {
                (D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED)
            } else {
                (D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN)
            };
            pen.BeginFigure(all[0], begin);
            pen.AddLines(&all[1..]);
            pen.EndFigure(end);
            pen.Close()?;
            Ok(path)
        }
    }

    /// Corners as in the page's drawings; `dash` counts in points, Direct2D in widths of the line.
    fn stroke(&self, wide: f32, dash: f32) -> Result<ID2D1StrokeStyle> {
        let dashes = [dash / wide; 2];
        let mut how = D2D1_STROKE_STYLE_PROPERTIES {
            lineJoin: D2D1_LINE_JOIN_MITER_OR_BEVEL,
            miterLimit: 4.0,
            ..Default::default()
        };
        if dash > 0.0 {
            how.dashStyle = D2D1_DASH_STYLE_CUSTOM;
        }
        unsafe { self.make.CreateStrokeStyle(&how, (dash > 0.0).then_some(&dashes[..])) }
    }

    /// Draws all of it. Gives back the pictures that are not here in this size yet, and if another size of it stands in.
    fn draw(
        &mut self,
        s: &Scene,
        fonts: &Fonts,
        marked: Option<(Mark, Mark)>,
    ) -> Result<Vec<(Wanted, bool)>> {
        self.turn += 1;
        let turn = self.turn;
        let town = s.ops.iter().find_map(|o| if let Op::World(w) = o { Some(w) } else { None });
        match town {
            Some(w) => {
                if let Err(e) = self.see(w) {
                    unsafe { self.card.0.GetDeviceRemovedReason() }.map_err(|_| e)?;
                }
            }
            // What it needs is given back.
            None => self.town = None,
        }
        let mut pictures = std::mem::take(&mut self.pictures);
        let mut films = std::mem::take(&mut self.films);
        // The time of the picture drawn last: one without a colour of its own (`none`) lies on it.
        let mut under = i64::MIN;
        let (on, brush) = (&self.on, &self.brush);
        let (mut missing, mut texts) = (Vec::new(), 0..);
        let (mut open, mut by, mut strong): (Vec<Open>, _, _) = (Vec::new(), (0.0, 0.0), 1.0f32);
        // Each thing by itself, not all in one layer: that would take the colour smoothing off the text, and it would jump at the end.
        let faint = |c: u32, strong: f32| {
            let c = color(c);
            D2D1_COLOR_F { a: c.a * strong, ..c }
        };
        self.comes = false;
        let town = self.town.as_ref().and_then(|t| t.1.as_ref());
        // From here to EndDraw nothing gives up: what cannot be drawn is left out.
        unsafe {
            on.BeginDraw();
            on.SetTransform(&moved(1.0, 0.0, 0.0));
            on.Clear(Some(&color(BG)));
            for op in &s.ops {
                match op {
                    Op::Fill { r, round, color: c } => {
                        brush.SetColor(&faint(*c, strong));
                        if *round > 0.0 {
                            on.FillRoundedRectangle(&rounded(self.whole(*r), *round), brush);
                        } else {
                            // By its edges, so that neighbours neither blend nor leave a gap.
                            let f = frect(*r);
                            let mut f = D2D_RECT_F {
                                left: self.snap(f.left),
                                top: self.snap(f.top),
                                right: self.snap(f.right),
                                bottom: self.snap(f.bottom),
                            };
                            if r.h > 0.0 {
                                f.bottom = f.bottom.max(f.top + 1.0 / self.scale);
                            }
                            on.FillRectangle(&f, brush);
                        }
                    }
                    Op::Ring { r, round, color: c } => {
                        brush.SetColor(&faint(*c, strong));
                        on.DrawRoundedRectangle(&rounded(self.whole(*r), *round), brush, 2.0, None);
                    }
                    Op::Line { points, wide, dash, color: c } => {
                        brush.SetColor(&faint(*c, strong));
                        if let ([a, b], true) = (&points[..], *dash <= 0.0) {
                            on.DrawLine(vector(a), vector(b), brush, *wide, None);
                        } else if points.len() > 1
                            && *wide > 0.0
                            && let (Ok(f), Ok(how)) =
                                (self.figure(points, false), self.stroke(*wide, *dash))
                        {
                            on.DrawGeometry(&f, brush, *wide, &how);
                        }
                    }
                    Op::Shape { points, color: c } => {
                        brush.SetColor(&faint(*c, strong));
                        if points.len() > 2
                            && let Ok(f) = self.figure(points, true)
                        {
                            on.FillGeometry(&f, brush, None);
                        }
                    }
                    Op::Circle { at, radius, color: c } => {
                        brush.SetColor(&faint(*c, strong));
                        let point = vector(at);
                        on.FillEllipse(
                            &D2D1_ELLIPSE { point, radiusX: *radius, radiusY: *radius },
                            brush,
                        );
                    }
                    Op::Text { r, text, font, right, wrap, color: c, copy } => {
                        let piece = Piece {
                            r: *r,
                            seen: *r,
                            text,
                            font: *font,
                            right: *right,
                            wrap: *wrap,
                        };
                        let nth = if *copy { texts.next() } else { None };
                        let Some((t, at)) = fonts.lay(&piece) else { continue };
                        if let Some(nth) = nth
                            && let Some((a, b)) = marked.filter(|(a, b)| a.0 <= nth && nth <= b.0)
                        {
                            let from = if a.0 == nth { a.1 } else { 0 };
                            let to = if b.0 == nth { b.1 } else { text.encode_utf16().count() };
                            brush.SetColor(&faint(0xff2f5d73, strong));
                            for m in places(&t, from, to).iter().filter(|m| m.top < at.h) {
                                let w = m.width.min(at.w - m.left);
                                on.FillRectangle(
                                    &frect(rect(at.x + m.left, at.y + m.top, w, m.height)),
                                    brush,
                                );
                            }
                        }
                        brush.SetColor(&faint(if self.plain { loud(*c) } else { *c }, strong));
                        on.DrawTextLayout(
                            Vector2 { x: at.x, y: at.y },
                            &t,
                            brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        );
                    }
                    Op::Picture { r, round, path, at, none, whole, film } => {
                        let r = self.whole(*r);
                        let px = |v: f32| (v * self.scale).round() as u32;
                        let key = (path.clone(), *at, px(r.w), px(r.h), *whole);
                        // How far it has come: until then the one before it is seen, or while this size is read, another one.
                        let come = pictures.get(&key).map_or(0.0, |p| {
                            let part = |t: Instant| t.elapsed().div_duration_f32(COMES).min(1.0);
                            p.2.map_or(1.0, |t| 1.0 - (1.0 - part(t)).powi(3))
                        });
                        let on_it = if *none == 0 { under } else { i64::MIN };
                        under = *at;
                        let before = stands_in(pictures.iter().map(|p| (p.0, p.1.1)), &key, on_it);
                        if pictures.contains_key(&key) {
                            self.comes |= come < 1.0;
                        } else if key.2 > 0 && key.3 > 0 && !path.as_os_str().is_empty() {
                            missing.push((key.clone(), before.is_some()));
                        }
                        let area = rounded(r, *round);
                        let lay = |map: &ID2D1Bitmap, fits: bool, strong: f32| {
                            // What sticks out over the place is cut on both sides alike.
                            let size = map.GetSize();
                            let (across, down) = (r.w / size.width, r.h / size.height);
                            let k = match (whole, fits) {
                                (true, _) => across.min(down),
                                (_, true) => 1.0,
                                _ => across.max(down),
                            };
                            let middle = |a: f32, long: f32, have: f32| {
                                self.snap(a + (long - have * k) / 2.0)
                            };
                            let to = moved(
                                k,
                                middle(r.x, r.w, size.width),
                                middle(r.y, r.h, size.height),
                            );
                            let how = D2D1_BRUSH_PROPERTIES { opacity: strong, transform: to };
                            let Ok(map) = on.CreateBitmapBrush(map, None, Some(&how)) else {
                                return false;
                            };
                            // Beside it there is nothing of it to draw.
                            let (w, h) = (size.width * k, size.height * k);
                            let (x, y) = (r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0);
                            let its = if *whole { rounded(rect(x, y, w, h), *round) } else { area };
                            on.FillRoundedRectangle(&its, &map);
                            true
                        };
                        let mut show = |key: &Wanted, strong: f32| {
                            let Some((map, last, _)) = pictures.get_mut(key) else { return false };
                            *last = turn;
                            lay(map, (key.2, key.3) == (px(r.w), px(r.h)), strong)
                        };
                        // Also once the film has ended, until there is a newer picture: nothing steps back in time.
                        let film = films.get_mut(film).filter(|f| f.1 >= *at);
                        if let Some((map, _, last)) = film {
                            *last = turn;
                            lay(map, false, strong);
                            continue;
                        }
                        if come < 1.0 && !before.is_some_and(|b| show(&b, strong)) {
                            brush.SetColor(&faint(*none, strong));
                            on.FillRoundedRectangle(&area, brush);
                        }
                        if come > 0.0 {
                            show(&key, strong * come);
                        }
                    }
                    Op::World(w) => {
                        let r = frect(self.whole(w.r));
                        if let Some(town) = town {
                            let how = D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
                            on.DrawBitmap(town, Some(&r), strong, how, None);
                        }
                    }
                    Op::Clip(r) => {
                        on.PushAxisAlignedClip(&frect(*r), D2D1_ANTIALIAS_MODE_ALIASED);
                        open.push(Open::Clip);
                    }
                    Op::Unclip => {
                        if open.pop_if(|o| matches!(o, Open::Clip)).is_some() {
                            on.PopAxisAlignedClip();
                        }
                    }
                    Op::Fade { alpha, dx, dy } => {
                        open.push(Open::Fade(by, strong));
                        by = (by.0 + self.snap(*dx), by.1 + self.snap(*dy));
                        strong *= alpha.clamp(0.0, 1.0);
                        on.SetTransform(&moved(1.0, by.0, by.1));
                    }
                    Op::Unfade => {
                        if let Some(Open::Fade(was, how)) =
                            open.pop_if(|o| matches!(o, Open::Fade(..)))
                        {
                            (by, strong) = (was, how);
                            on.SetTransform(&moved(1.0, by.0, by.1));
                        }
                    }
                }
            }
            // What a scene forgot to close; else Direct2D throws the whole picture away.
            while let Some(o) = open.pop() {
                if matches!(o, Open::Clip) {
                    on.PopAxisAlignedClip();
                }
            }
            let done = on.EndDraw(None, None);
            // A big one is a few MB, and a player has a new one every 2 s: only those that are seen are kept.
            pictures.retain(|k, p| p.1 == turn || !k.4);
            films.retain(|_, f| f.2 == turn);
            (self.pictures, self.films) = (pictures, films);
            done?;
        }
        Ok(missing)
    }
}

// ---- The window

/// Where the bar of a part begins, and how long it is.
fn bar(s: &Scroll) -> (f32, f32) {
    let long = (s.r.h * s.r.h / (s.r.h + s.reach)).max(24.0).min(s.r.h);
    (s.r.y + (s.r.h - long) * (s.at / s.reach).clamp(0.0, 1.0), long)
}

/// The view's scene, with the bars on it.
fn scene(ui: &mut Ui, size: (f32, f32), now: i64, fonts: &Fonts) -> Scene {
    let mut s = ui.scene(size, now, fonts);
    for part in s.scrolls.iter().filter(|s| s.reach > 0.0) {
        let (y, long) = bar(part);
        let r = rect(part.r.x + part.r.w - 7.0, y, 4.0, long);
        s.ops.push(Op::Fill { r, round: 2.0, color: ON });
    }
    s
}

/// How much of the window can be seen.
#[derive(Clone, Copy, PartialEq)]
enum Seen {
    Open,
    Covered,
    Minimised,
}
type Said = std::result::Result<(), String>;

struct App {
    hwnd: HWND,
    home: PathBuf,
    /// The folder of the Roblox Player's tool. `None`: Windows does not say where that would be.
    player: PathBuf,
    ui: Ui,
    /// One for each folder: a slow one holds up nobody.
    watch: [Watch; 2],
    line: Line,
    live: Sender<Live>,
    /// `live` was told that its page can be seen.
    lives: bool,
    seen: Seen,
    d2d: ID2D1Factory1,
    fonts: Fonts,
    canvas: Option<(IDXGISwapChain, Canvas)>,
    /// What is on the screen, or will be with the next WM_PAINT.
    scene: Scene,
    /// Something moved when the scene was made, so another one follows.
    moving: bool,
    mouse: Option<(f32, f32)>,
    /// What the mouse went down on.
    down: Option<Hit>,
    /// Where the selection began and where it is now.
    marked: Option<(Mark, Mark)>,
    marking: bool,
    /// The bar that the mouse holds, and how far below its top.
    drag: Option<(usize, f32)>,
    /// The number of the spot the focus is on, or was on last.
    last: usize,
    /// When the timer rings for a scene that changes by itself.
    alarm: Option<i64>,
    /// Pictures that are read now, that the last drawing lacked, and that cannot be read.
    busy: HashSet<PathBuf>,
    wanted: Vec<Wanted>,
    /// Who is filmed, by its program.
    films: HashMap<u32, Film>,
    /// When `rbx` was last told whom he looks at.
    told_rbx: i64,
    bad: HashSet<Wanted>,
    /// For the screen reader: the spots' numbers, the next one, and what it was told.
    ids: Vec<(i32, Hit, Role)>,
    next: i32,
    told: bool,
    /// Why the last drawing did not work.
    failed: Option<Error>,
    drawn: u64,
    /// When the last picture was drawn, and when he last touched the window.
    painted: i64,
    touched: i64,
    /// The window of a new kit that was called to take this one's place, and which file it is from.
    heir: Option<(Child, Stamp)>,
    count: bool,
}

impl App {
    fn scale(&self) -> f32 {
        unsafe { GetDpiForWindow(self.hwnd).max(1) as f32 / 96.0 }
    }
    fn pixels(&self) -> D2D_SIZE_U {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        D2D_SIZE_U { width: r.right.max(1) as u32, height: r.bottom.max(1) as u32 }
    }
    fn selection(&self) -> Option<(Mark, Mark)> {
        self.marked.map(|(a, b)| (a.min(b), a.max(b))).filter(|(a, b)| a != b)
    }
    fn again(&self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    /// Lays the window out. True when that is not what is on the screen already.
    fn lay(&mut self) -> bool {
        let (now, px, scale) = (now(), self.pixels(), self.scale());
        let size = (px.width as f32 / scale, px.height as f32 / scale);
        let focus = self.ui.focused().cloned();
        let new = scene(&mut self.ui, size, now, &self.fonts);
        self.moving = self.ui.moves(now); // laying out may have set something going
        // The view may have moved the focus while it laid itself out.
        if self.ui.focused() != focus.as_ref() {
            self.told = false;
        }
        if let Some(i) = self.ui.focused().and_then(|h| pick::find(&new, h, self.last)) {
            self.last = i;
        }
        let wake = self.ui.wake(now);
        if wake != self.alarm {
            self.alarm = wake;
            unsafe {
                match wake {
                    Some(at) => {
                        let ms = (at - now).clamp(16, 3_600_000) as u32;
                        SetTimer(Some(self.hwnd), AGAIN, ms, None);
                    }
                    None => drop(KillTimer(Some(self.hwnd), AGAIN)),
                }
            }
        }
        let changed = new != self.scene;
        if changed {
            if pieces(&new).len() != pieces(&self.scene).len() {
                (self.marked, self.marking) = (None, false);
            }
            (self.scene, self.told) = (new, false);
        }
        changed || self.moving || self.failed.is_some()
    }
    fn refresh(&mut self) {
        if self.seen == Seen::Open && self.lay() {
            self.again();
        }
    }

    /// Finds out if anything of the window can be seen, and rests or wakes up.
    fn look(&mut self) {
        let is = match unsafe { IsIconic(self.hwnd) }.as_bool() {
            true => Seen::Minimised,
            false if covered(self.hwnd) => Seen::Covered,
            false => Seen::Open,
        };
        let was = std::mem::replace(&mut self.seen, is);
        if (was == Seen::Open) != (is == Seen::Open) {
            self.watch.iter().for_each(|w| w.hide(is != Seen::Open));
        }
        if is == Seen::Covered {
            // Not everything that uncovers a window is told.
            unsafe { SetTimer(Some(self.hwnd), LOOK, 1000, None) };
        }
        if is == Seen::Open && was != is {
            self.touched = now();
            self.refresh();
        }
        if is == Seen::Open && now() - self.touched > REST {
            self.renew();
        }
    }

    /// Lies another kit where this one came from, its window takes the place of this one (`run`). Does it not come, this one stays,
    /// and calls no second time for the same file.
    fn renew(&mut self) {
        let Some(new) = newer() else { return };
        if let Some((child, file)) = &mut self.heir
            && (*file == new || matches!(child.try_wait(), Ok(None)))
        {
            return;
        }
        save_place(self.hwnd);
        let more = std::env::args_os().skip(1);
        let calls = std::env::current_exe().and_then(|me| {
            let mut c = Command::new(me);
            c.args(more);
            c.env(INSTEAD, format!("{}:{}", self.hwnd.0 as isize, std::process::id()));
            c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            c.creation_flags(DETACHED_PROCESS.0).spawn()
        });
        // It may still be written to: a second later it is asked again.
        self.heir = calls.ok().map(|child| (child, new));
    }

    fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        unsafe { BeginPaint(self.hwnd, &mut ps) };
        // The size may have changed without a message that got through.
        self.lay();
        let done = self.draw();
        let _ = unsafe { EndPaint(self.hwnd, &ps) };
        match done {
            Ok(()) => {
                // At most one picture for each of the display's; about 60 a second are enough for what moves while he only looks on.
                let calm = now() - self.touched > 1000;
                let _ = unsafe { DwmFlush() };
                let rest = if self.ui.strolls() { 31 } else { 15 };
                while calm && now() - self.painted < rest && unsafe { DwmFlush() }.is_ok() {}
                self.painted = now();
                self.drawn += 1;
                self.failed = None;
                let px = self.pixels();
                PAINTED.set((px.width as i32, px.height as i32));
                let comes = self.canvas.as_ref().is_some_and(|c| c.1.comes);
                if (self.moving || comes) && self.seen == Seen::Open {
                    self.again();
                }
            }
            Err(e) => {
                self.canvas = None;
                // A lost device is made again at once; anything else, or a second failure, with the next reading.
                let lost = [
                    D2DERR_RECREATE_TARGET,
                    DXGI_ERROR_DEVICE_REMOVED,
                    DXGI_ERROR_DEVICE_RESET,
                    DXGI_ERROR_DEVICE_HUNG,
                ];
                if self.failed.is_none() && lost.contains(&e.code()) {
                    self.again();
                }
                self.failed = Some(e);
            }
        }
    }

    /// The smoothing the owner has set for this display.
    fn smooth(&self) {
        if let Some((_, Canvas { on, .. })) = &self.canvas {
            unsafe {
                let screen = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
                if let Ok(p) = self.fonts.write.CreateMonitorRenderingParams(screen) {
                    on.SetTextRenderingParams(&p);
                }
            }
        }
    }

    fn draw(&mut self) -> Result<()> {
        let (size, scale) = (self.pixels(), self.scale());
        if self.canvas.as_ref().is_none_or(|c| c.1.scale != scale) {
            self.canvas = None; // a window has one at a time
            self.fonts.fit(scale)?;
            let canvas = Canvas::new(&self.d2d, scale)?;
            let how = DXGI_SWAP_CHAIN_DESC {
                BufferDesc: DXGI_MODE_DESC {
                    Width: size.width,
                    Height: size.height,
                    Format: FORMAT.format,
                    ..Default::default()
                },
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 1,
                OutputWindow: self.hwnd,
                Windowed: true.into(),
                SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
                Flags: 0,
            };
            let mut chain = None;
            unsafe {
                let card = canvas.card.0.cast::<IDXGIDevice>()?.GetAdapter()?;
                let make: IDXGIFactory = card.GetParent()?;
                make.CreateSwapChain(&canvas.card.0, &how, &mut chain).ok()?;
                // Alt+Enter is not ours.
                make.MakeWindowAssociation(self.hwnd, DXGI_MWA_NO_WINDOW_CHANGES)?;
            }
            self.canvas = Some((chain.ok_or(E_FAIL)?, canvas));
            self.smooth();
        }
        let marked = self.selection();
        let Some((chain, canvas)) = &mut self.canvas else { return Ok(()) };
        unsafe {
            let was = canvas.page.GetTarget().ok().map(|_| canvas.page.GetPixelSize());
            if was.is_none_or(|w| (w.width, w.height) != (size.width, size.height)) {
                canvas.page.SetTarget(None);
                if was.is_some() {
                    let same = DXGI_FORMAT_UNKNOWN;
                    chain.ResizeBuffers(0, size.width, size.height, same, Default::default())?;
                }
                let to: IDXGISurface = chain.GetBuffer(0)?;
                let how = D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
                let how = canvas.sort(D2D1_ALPHA_MODE_IGNORE, how);
                let to = canvas.page.CreateBitmapFromDxgiSurface(&to, Some(&how))?;
                canvas.page.SetTarget(&to);
            }
        }
        let missing = canvas.draw(&self.scene, &self.fonts, marked)?;
        // Not waiting for the display here: `paint` does.
        unsafe { chain.Present(0, DXGI_PRESENT(0)).ok()? };
        // What stands in is good enough until nothing moves any more.
        let moves = self.moving && !self.ui.strolls();
        let now = missing.into_iter().filter(|(_, stands_in)| !(moves && *stands_in));
        self.wanted = now.map(|m| m.0).collect();
        self.ask();
        self.film();
        Ok(())
    }

    /// Has the players and games filmed that were just drawn, and nobody else: all this ends with the drawing, so also when the window is covered or gone.
    /// A look costs a client something, so no more of them than an eye needs, and under a big picture the small ones rest.
    fn film(&mut self) {
        let (now, scale) = (now(), self.scale());
        let one = |o: &Op| match o {
            // Without a file nothing says how new it is: a game is there as long as its window is.
            Op::Picture { film, at, r, whole, path, .. }
                if *film > 0 && (now - at < FRESH || path.as_os_str().is_empty()) =>
            {
                Some((*film, (r.w * scale) as u32, *whole))
            }
            _ => None,
        };
        let mut all: Vec<_> = self.scene.ops.iter().filter_map(one).collect();
        let big = self.scene.ops.iter().any(|o| matches!(o, Op::Picture { whole: true, .. }));
        all.retain(|f| f.2 == big);
        all.sort(); // the widest place of one player is its last, and counts
        let is_on = |pid: &u32| all.iter().any(|f| f.0 == *pid);
        self.films.iter().filter(|f| !is_on(f.0)).for_each(|f| f.1.stop());
        self.films.retain(|pid, f| is_on(pid) || !f.over());
        for (pid, wide, _) in all {
            let game = self.ui.is_game(pid);
            if self.films.get(&pid).is_none_or(Film::over) {
                let hwnd = self.hwnd.0 as isize;
                let told = move || unsafe {
                    let hwnd = HWND(hwnd as *mut c_void);
                    PostMessageW(Some(hwnd), FILMED, WPARAM(pid as usize), LPARAM(0)).is_ok()
                };
                self.films.insert(pid, Film::new(pid, game, told));
            }
            self.films[&pid].want(wide, if big { 30 } else { 15 });
            if big && !game && now - self.told_rbx >= 1000 {
                self.told_rbx = now;
                data::watches(&self.player, pid);
            }
        }
    }
    /// Tells the view which of them give pictures.
    fn filmed(&mut self) {
        let mut all: Vec<_> = self.films.iter().filter(|f| f.1.runs()).map(|f| *f.0).collect();
        all.sort();
        if all != self.ui.films {
            self.ui.films = all;
            self.refresh();
        }
    }

    /// Reads the wanted pictures on threads of their own: a big one takes a tenth of a second. The next ones follow when one is there.
    fn ask(&mut self) {
        for key in &self.wanted {
            if self.busy.len() >= 3 {
                return;
            }
            if self.bad.contains(key) || !self.busy.insert(key.0.clone()) {
                continue;
            }
            let (key, hwnd) = (key.clone(), self.hwnd.0 as isize);
            std::thread::spawn(move || {
                let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                let got = read_picture(&key).ok();
                post(hwnd, NEW_PICTURE, (key, got));
            });
        }
    }

    // ---- What he does

    fn act(&mut self, act: Option<Act>) {
        let Some(act) = act else { return };
        let done = match &act {
            // No number is in both folders.
            Act::Open(job) => return self.watch.iter().for_each(|w| w.open(*job)),
            Act::Keep => return write_own("view", self.ui.kept().as_bytes()),
            Act::Respond { ask, yes } => data::respond(&self.home, ask.id, *yes, ask),
            Act::Pause { on, player: true } => data::pause(&self.player, *on),
            Act::Pause { on, .. } => data::pause(&self.home, *on),
            Act::Stop(job) => {
                // This one waits for the program that runs the job.
                let home = if data::is_player(*job) { &self.player } else { &self.home };
                let (job, home, hwnd) = (*job, home.clone(), self.hwnd.0 as isize);
                std::thread::spawn(move || {
                    let done: Said = data::stop(&home, job);
                    post(hwnd, STOPPED, (act, done));
                });
                return;
            }
            Act::Phone(on) => return self.phone(|l| l.switch(*on)),
            Act::Guard(on) => return drop(self.live.send(Live::Turn(*on))),
            Act::Login(_) | Act::Join(..) | Act::Leave(_) => {
                let hwnd = self.hwnd.0 as isize;
                std::thread::spawn(move || {
                    let done: Said = match &act {
                        Act::Join(id, link) => data::join(*id, link),
                        Act::Leave(id) => data::leave(*id),
                        Act::Login(who) => data::login(*who),
                        _ => return,
                    };
                    // First how it stands now, else its button would be back for a moment.
                    post(hwnd, GUARD, (None::<data::Turn>, data::live(None)));
                    post(hwnd, STOPPED, (act, done));
                });
                return;
            }
            Act::Link => return self.ui.link(&paste(self.hwnd)),
            Act::Address(text) => {
                let text = if text.is_empty() { paste(self.hwnd) } else { text.clone() };
                return self.phone(|l| l.address(&text));
            }
            Act::Code => return self.phone(Line::code),
            Act::Forget(id) => return self.phone(|l| l.forget(*id)),
        };
        self.said(act, done);
    }
    fn said(&mut self, act: Act, done: Said) {
        self.watch.iter().for_each(Watch::again);
        self.ui.said(act, done, now());
    }
    fn phone(&mut self, f: impl FnOnce(&mut Line)) {
        f(&mut self.line);
        self.ui.phone = self.line.shown();
    }

    fn mark(&self, at: (f32, f32), inside: bool) -> Option<Mark> {
        let all = pieces(&self.scene);
        let i = pick::nearest(&all, at)?;
        Some((i, self.fonts.mark(&all[i], at, inside)))
    }
    fn on_text(&self, at: (f32, f32)) -> bool {
        pick::hit(&self.scene, at).is_none() && pieces(&self.scene).iter().any(|p| p.seen.has(at))
    }
    /// Between the texts and close around them a selection can begin too.
    fn near_text(&self, at: (f32, f32)) -> bool {
        let all = pieces(&self.scene);
        let seen = all.iter().map(|p| p.seen).filter(|r| r.w > 0.0 && r.h > 0.0);
        let around = seen.reduce(|a, b| {
            let (left, top) = (a.x.min(b.x), a.y.min(b.y));
            let (right, low) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
            rect(left, top, right - left, low - top)
        });
        around.is_some_and(|r| rect(r.x - 20.0, r.y - 20.0, r.w + 40.0, r.h + 40.0).has(at))
    }

    fn mouse_down(&mut self, at: (f32, f32), twice: bool) {
        self.marked = None;
        let on_bar =
            |s: &Scroll| s.reach > 0.0 && rect(s.r.x + s.r.w - 12.0, s.r.y, 12.0, s.r.h).has(at);
        if let Some(n) = self.scene.scrolls.iter().rposition(on_bar) {
            let (y, long) = bar(&self.scene.scrolls[n]);
            // Beside the bar: its middle comes to the mouse.
            let held = if at.1 >= y && at.1 < y + long { at.1 - y } else { long / 2.0 };
            self.drag = Some((n, held));
            self.drag_to(at.1);
        } else if let Some(spot) = pick::hit(&self.scene, at) {
            if !spot.off {
                self.down = Some(spot.does.clone());
                // The ring goes, its place stays: Tab goes on from here.
                self.last = pick::find(&self.scene, &spot.does, self.last).unwrap_or(self.last);
            }
        } else if self.near_text(at) {
            if twice {
                self.marked = self.mark(at, true).and_then(|(i, unit)| {
                    let (a, b) = pick::word_at(pieces(&self.scene).get(i)?.text, unit);
                    Some(((i, a), (i, b)))
                });
            } else {
                self.marked = self.mark(at, false).map(|m| (m, m));
                self.marking = self.marked.is_some();
            }
        }
        self.ui.focus(None);
        self.told = false;
        self.ui.down(self.down.as_ref(), now());
        if self.drag.is_none() {
            // Whoever has no right button turns the Town with Shift.
            self.ui.grab(at, unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0);
        }
        unsafe { SetCapture(self.hwnd) };
        self.again();
    }

    fn drag_to(&mut self, y: f32) {
        if let Some((n, held)) = self.drag
            && let Some(s) = self.scene.scrolls.get(n)
        {
            let room = (s.r.h - bar(s).1).max(1.0);
            let to = ((y - held - s.r.y) / room * s.reach).clamp(0.0, s.reach.max(0.0));
            self.ui.scroll(n, to, now());
        }
    }

    /// The mouse let go, or something else took it.
    fn mouse_up(&mut self, at: Option<(f32, f32)>) {
        (self.drag, self.marking) = (None, false);
        self.ui.let_go(now());
        let Some(down) = self.down.take() else { return };
        self.ui.down(None, now());
        // Only where it went down: who slides off has thought better of it.
        let spot = at.and_then(|at| pick::hit(&self.scene, at));
        if spot.is_some_and(|s| !s.off && s.does == down) {
            let act = self.ui.press(&down, now());
            self.act(act);
        }
    }

    fn wheel(&mut self, turn: i16, at: (f32, f32)) {
        let mut lines = 3u32;
        system(SPI_GETWHEELSCROLLLINES, 0, &mut lines);
        // Three lines a notch are 100 points, as in a browser. "One page a notch" comes as the biggest number.
        let notch = if lines == u32::MAX {
            let part = self.scene.scrolls.iter().rev().find(|s| s.r.has(at));
            part.map_or(self.scene.size.1, |s| s.r.h) - 40.0
        } else {
            lines as f32 * 100.0 / 3.0
        };
        self.ui.wheel(at, -turn as f32 / 120.0 * notch, turn % 120 == 0, now());
    }

    fn focus(&mut self, i: usize) {
        let Some(spot) = self.scene.spots.get(i).filter(|s| s.role != Role::Text && !s.off) else {
            return;
        };
        (self.last, self.told) = (i, false);
        self.ui.focus(Some(spot.does.clone()));
    }
    fn press(&mut self, i: usize) {
        let spot = self.scene.spots.get(i).filter(|s| s.role != Role::Text && !s.off);
        if let Some(does) = spot.map(|s| s.does.clone()) {
            // It may turn the page under a mouse button that is held: that click is off.
            self.down = None;
            let act = self.ui.press(&does, now());
            self.act(act);
        }
    }
    fn focused(&self) -> Option<usize> {
        self.ui.focused().and_then(|h| pick::find(&self.scene, h, self.last))
    }

    fn key(&mut self, key: VIRTUAL_KEY, repeats: bool) {
        let held = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        if !held(VK_CONTROL) && self.ui.steer(key.0, true) {
            return;
        }
        let key = match key {
            VK_TAB if held(VK_CONTROL) && held(VK_SHIFT) => Key::LastPage,
            VK_TAB if held(VK_CONTROL) => Key::NextPage,
            VK_TAB => {
                if let Some(i) = pick::next(&self.scene, self.focused(), self.last, held(VK_SHIFT))
                {
                    self.focus(i);
                }
                return;
            }
            // Held down they would press again and again.
            VK_RETURN | VK_SPACE if repeats => return,
            VK_RETURN | VK_SPACE if let Some(i) = self.focused() => return self.press(i),
            VK_RETURN => Key::Enter,
            VK_UP => Key::Up,
            VK_DOWN => Key::Down,
            VK_PRIOR => Key::PageUp,
            VK_NEXT => Key::PageDown,
            VK_HOME => Key::Home,
            VK_END => Key::End,
            VK_ESCAPE => Key::Escape,
            VK_A if held(VK_CONTROL) => {
                let all = pieces(&self.scene);
                let end = all.last().map(|p| (all.len() - 1, p.text.encode_utf16().count()));
                self.marked = end.map(|end| ((0, 0), end));
                return self.again();
            }
            VK_V if held(VK_CONTROL) => {
                if !repeats && self.ui.takes_link() {
                    self.act(Some(Act::Link));
                }
                return;
            }
            VK_C if held(VK_CONTROL) => {
                if let Some((a, b)) = self.selection() {
                    let _ = copy(self.hwnd, &pick::copied(&pieces(&self.scene), a, b));
                }
                return;
            }
            _ => return,
        };
        // A button that is held may be another question's after this key: that click is over.
        self.down = None;
        let act = self.ui.key(key, now());
        self.told = false;
        self.act(act);
    }

    /// What the screen reader gets, when it does not have it yet. A spot that stays keeps its number.
    fn nodes(&mut self) -> Option<(Vec<aloud::Node>, Option<i32>, f32)> {
        if self.told {
            return None;
        }
        self.told = true;
        let mut old: Vec<_> = std::mem::take(&mut self.ids).into_iter().map(Some).collect();
        let mut nodes = Vec::new();
        for (i, s) in self.scene.spots.iter().enumerate() {
            let same = |o: &Option<(i32, Hit, Role)>| matches!(o, Some(o) if o.1 == s.does && o.2 == s.role);
            let at = if old.get(i).is_some_and(same) { Some(i) } else { old.iter().position(same) };
            let id = at.and_then(|i| old[i].take()).map_or_else(
                || {
                    self.next += 1;
                    self.next
                },
                |o| o.0,
            );
            self.ids.push((id, s.does.clone(), s.role));
            let (r, role, name) = (s.r, s.role, s.name.clone());
            nodes.push(aloud::Node { id, r, role, name, on: s.on, off: s.off });
        }
        let focus = self.ui.focused().and_then(|h| pick::find(&self.scene, h, self.last));
        let focus = focus.map(|i| self.ids[i].0);
        Some((nodes, focus, self.scale()))
    }
}

fn copy(hwnd: HWND, text: &str) -> Result<()> {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        OpenClipboard(Some(hwnd))?;
        let put = || {
            EmptyClipboard()?;
            let m = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2)?;
            let to = GlobalLock(m).cast::<u16>();
            if to.is_null() {
                return Err(Error::from_thread());
            }
            to.copy_from_nonoverlapping(units.as_ptr(), units.len());
            let _ = GlobalUnlock(m);
            // From here on the memory is the clipboard's. 13: UTF-16 text.
            SetClipboardData(13, Some(HANDLE(m.0))).map(|_| ())
        };
        let done = put();
        CloseClipboard()?;
        done
    }
}

/// The clipboard's text, or nothing.
fn paste(hwnd: HWND) -> String {
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return String::new();
        }
        let mut text = String::new();
        if let Ok(h) = GetClipboardData(13) {
            let m = HGLOBAL(h.0);
            let from = GlobalLock(m).cast::<u16>();
            if !from.is_null() {
                // It ends with a zero, or with the memory. An address is short.
                let most = (GlobalSize(m) / 2).min(1000);
                let units = std::slice::from_raw_parts(from, most);
                let end = units.iter().position(|u| *u == 0).unwrap_or(most);
                text = String::from_utf16_lossy(&units[..end]);
                let _ = GlobalUnlock(m);
            }
        }
        let _ = CloseClipboard();
        text
    }
}

/// Hands something to the window's thread. When the window is gone, it is dropped here.
enum Live {
    /// Its page can be seen, or not any more.
    Seen(bool),
    Turn(data::Turn),
}
/// Asks `live` on a thread of its own, one thing after the other: when its page opens, every 5 s while it can be seen, and what he turns.
fn live(hwnd: isize) -> Sender<Live> {
    let (tell, told) = channel();
    std::thread::spawn(move || {
        let mut seen = false;
        loop {
            let wait = Duration::from_secs(if seen { 5 } else { u64::from(u32::MAX) });
            let turn = match told.recv_timeout(wait) {
                Ok(Live::Seen(is)) => {
                    seen = is;
                    None
                }
                Ok(Live::Turn(on)) => Some(on),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if seen || turn.is_some() {
                post(hwnd, GUARD, (turn, data::live(turn)));
            }
        }
    });
    tell
}

fn post<T>(hwnd: isize, message: u32, what: T) {
    let p = Box::into_raw(Box::new(what));
    unsafe {
        if PostMessageW(Some(HWND(hwnd as *mut c_void)), message, WPARAM(0), LPARAM(p as isize))
            .is_err()
        {
            drop(Box::from_raw(p));
        }
    }
}

/// One of Windows' settings; what cannot be read stays as it is.
fn system<T>(what: SYSTEM_PARAMETERS_INFO_ACTION, size: u32, to: &mut T) {
    let to = Some((to as *mut T).cast());
    let _ = unsafe { SystemParametersInfoW(what, size, to, Default::default()) };
}
fn still() -> bool {
    let mut on = BOOL(1);
    system(SPI_GETCLIENTAREAANIMATION, 0, &mut on);
    !on.as_bool()
}
fn high_contrast() -> bool {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut h = HIGHCONTRASTW { cbSize: size, ..Default::default() };
    system(SPI_GETHIGHCONTRAST, size, &mut h);
    h.dwFlags.contains(HCF_HIGHCONTRASTON)
}

fn dwm<T: Default>(hwnd: HWND, what: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut v = T::default();
    unsafe { DwmGetWindowAttribute(hwnd, what, (&raw mut v).cast(), size_of::<T>() as u32) }
        .ok()?;
    Some(v)
}
fn set_dwm(hwnd: HWND, what: DWMWINDOWATTRIBUTE, v: u32) {
    let _ = unsafe { DwmSetWindowAttribute(hwnd, what, (&raw const v).cast(), 4) };
}

/// True when the window is on another desktop, or when one solid window hides all of it. Several that hide it together are not noticed: it goes on, that is all.
fn covered(hwnd: HWND) -> bool {
    let hidden = |w| dwm::<u32>(w, DWMWA_CLOAKED).unwrap_or(0);
    unsafe {
        if GetForegroundWindow() == hwnd {
            return false;
        }
        // 1: by this program itself, only while it starts.
        if hidden(hwnd) > 1 {
            return true;
        }
        let Some(me) = dwm::<RECT>(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS) else { return false };
        let clear = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP).0;
        let mut over = hwnd;
        // The order may change while it is walked through, so there is an end to it.
        for _ in 0..1000 {
            let Ok(next) = GetWindow(over, GW_HWNDPREV) else { return false };
            over = next;
            if IsWindowVisible(over).as_bool()
                && !IsIconic(over).as_bool()
                && GetWindowLongPtrW(over, GWL_EXSTYLE) as u32 & clear == 0
                && let Some(r) = dwm::<RECT>(over, DWMWA_EXTENDED_FRAME_BOUNDS)
                && r.left <= me.left
                && r.top <= me.top
                && r.right >= me.right
                && r.bottom >= me.bottom
                && hidden(over) == 0
                // No region: a window with one has holes or corners.
                && GetWindowRgnBox(over, &mut RECT::default()).0 == 0
            {
                return true;
            }
        }
        false
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// How much of the inside is drawn, in pixels.
    static PAINTED: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
}
/// `None` inside of itself: Windows calls the window again from some of its own functions. Those calls get the default answer.
fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|app| app.try_borrow_mut().ok().and_then(|mut app| app.as_mut().map(f)))
}

/// Tells the screen reader, if there is one, what is new.
fn tell_aloud(hwnd: HWND) {
    if aloud::asked()
        && let Some((nodes, focus, scale)) = with(App::nodes).flatten()
    {
        aloud::tell(hwnd, nodes, focus, scale);
    }
}

/// Another window came to the front, was moved, or was minimised.
unsafe extern "system" fn other(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    with(|app| {
        app.look();
        if app.seen == Seen::Covered {
            // Who closes is still there for a moment.
            unsafe { SetTimer(Some(app.hwnd), LOOK, 150, None) };
        }
    });
}

extern "system" fn window(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_GETOBJECT && aloud::wants(l) {
        tell_aloud(hwnd);
        return aloud::answer(hwnd, w, l);
    }
    let done = with(|app| {
        let done = handle(app, message, w, l);
        let lives = app.seen == Seen::Open && app.ui.on_players();
        if lives != app.lives {
            app.lives = lives;
            let _ = app.live.send(Live::Seen(lives));
        }
        done
    })
    .flatten();
    tell_aloud(hwnd);
    if let Some(r) = done {
        return LRESULT(r);
    }
    unsafe {
        match message {
            // Only what is new at the edges: over the picture it would flicker.
            WM_ERASEBKGND => {
                let ((right, low), mut r) = (PAINTED.get(), RECT::default());
                let _ = GetClientRect(hwnd, &mut r);
                let dc = HDC(w.0 as *mut c_void);
                SetDCBrushColor(dc, DARK);
                for r in [RECT { left: right, ..r }, RECT { top: low, ..r }] {
                    if r.left < r.right && r.top < r.bottom {
                        FillRect(dc, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
                    }
                }
                LRESULT(1)
            }
            WM_DPICHANGED => {
                // Outside of the app's borrow, because it sends messages of its own.
                let r = *(l.0 as *const RECT);
                let (w, h, how) =
                    (r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                let _ = SetWindowPos(hwnd, None, r.left, r.top, w, h, how);
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(l.0 as *mut MINMAXINFO);
                let dpi = GetDpiForWindow(hwnd) as i32;
                info.ptMinTrackSize = POINT { x: LEAST.0 * dpi / 96, y: LEAST.1 * dpi / 96 };
                LRESULT(0)
            }
            // The PC goes down: this program ends without a WM_DESTROY.
            WM_ENDSESSION if w.0 != 0 => {
                save_place(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                save_place(hwnd);
                aloud::end(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, w, l),
        }
    }
}

/// `None`: Windows does the usual.
fn handle(app: &mut App, message: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
    let scale = app.scale();
    let point = |x: i32, y: i32| (x as f32 / scale, y as f32 / scale);
    let (x, y) = ((l.0 as i16) as i32, ((l.0 >> 16) as i16) as i32);
    if matches!(message, WM_KEYFIRST..=WM_KEYLAST | WM_MOUSEFIRST..=WM_MOUSELAST) {
        app.touched = now();
    }
    match message {
        WM_PAINT => {
            app.paint();
            return Some(0);
        }
        FILMED => {
            let pid = w.0 as u32;
            // Taken in any case: only then it tells of the next one.
            if let Some(p) = app.films.get_mut(&pid).and_then(Film::take)
                && let Some((_, canvas)) = &mut app.canvas
                && app.seen == Seen::Open
            {
                let _ = canvas.film(pid, &p); // when the device is lost, the drawing finds out and makes a new one
                app.filmed();
                app.again();
            }
        }
        NEW_DATA => {
            let data = unsafe { Box::from_raw(l.0 as *mut Data) };
            app.filmed();
            app.ui.take(*data, now());
            app.ui.phone = app.line.shown();
            // Pictures that could not be read, half written ones too, get another try.
            app.bad.clear();
            app.ask();
            if app.count {
                eprintln!("{} drawings", app.drawn);
            }
            app.look();
        }
        NEW_PICTURE => {
            let (key, got) = *unsafe { Box::from_raw(l.0 as *mut (Wanted, Option<Pixels>)) };
            app.busy.remove(&key.0);
            let kept = match (got, &mut app.canvas) {
                (Some(p), Some((_, canvas))) => canvas.keep(key.clone(), &p, !app.ui.still).is_ok(),
                _ => false,
            };
            if kept {
                app.again();
            } else {
                app.bad.insert(key);
                app.ask();
            }
        }
        GUARD => {
            let (turn, got) = *unsafe { Box::from_raw(l.0 as *mut (Option<data::Turn>, _)) };
            app.ui.guard(turn, got);
        }
        STOPPED => {
            let (act, done) = *unsafe { Box::from_raw(l.0 as *mut (Act, Said)) };
            app.said(act, done);
        }
        WM_TIMER => {
            let _ = unsafe { KillTimer(Some(app.hwnd), w.0) };
            if w.0 == AGAIN {
                app.alarm = None;
            } else {
                app.look();
            }
        }
        aloud::DO => {
            if let Some(i) = app.ids.iter().position(|n| n.0 == w.0 as i32) {
                if l.0 == 0 {
                    app.press(i);
                } else {
                    app.focus(i);
                }
            }
        }
        WM_MOUSEMOVE => {
            let at = point(x, y);
            if app.mouse.is_none() {
                let mut t = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: app.hwnd,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut t) };
            }
            app.mouse = Some(at);
            // Neither left (1), right (2) nor middle (16) is down: let go where this window did not hear of it.
            if w.0 & 0x13 == 0 {
                app.ui.let_go(now());
            }
            if app.ui.mouse(app.mouse, now()) && app.down.take().is_some() {
                app.ui.down(None, now());
            }
            app.drag_to(at.1);
            if app.marking
                && let (Some(to), Some(m)) = (app.mark(at, false), &mut app.marked)
                && m.1 != to
            {
                m.1 = to;
                app.again();
            }
        }
        WM_MOUSELEAVE => {
            app.mouse = None;
            let _ = app.ui.mouse(None, now());
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            app.mouse_down(point(x, y), message == WM_LBUTTONDBLCLK)
        }
        WM_LBUTTONUP => {
            app.mouse_up(Some(point(x, y)));
            let _ = unsafe { ReleaseCapture() };
        }
        WM_CAPTURECHANGED => app.mouse_up(None),
        WM_RBUTTONDOWN | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => {
            app.ui.grab(point(x, y), true);
            unsafe { SetCapture(app.hwnd) };
        }
        WM_RBUTTONUP | WM_MBUTTONUP => {
            app.ui.let_go(now());
            let _ = unsafe { ReleaseCapture() };
        }
        WM_MOUSEWHEEL => {
            // This one message counts from the corner of the screen.
            let mut p = POINT { x, y };
            let _ = unsafe { ScreenToClient(app.hwnd, &mut p) };
            app.wheel((w.0 >> 16) as i16, point(p.x, p.y));
        }
        // Bit 30: it was down already.
        WM_KEYDOWN => app.key(VIRTUAL_KEY(w.0 as u16), l.0 >> 30 & 1 == 1),
        WM_KEYUP => drop(app.ui.steer(w.0 as u16, false)),
        // Let go while Alt is down. The rest of it is Windows' own.
        WM_SYSKEYUP => {
            app.ui.steer(w.0 as u16, false);
            return None;
        }
        WM_KILLFOCUS => app.ui.lost_focus(),
        WM_SETCURSOR if l.0 as u16 as u32 == HTCLIENT => {
            let text = app.marking || app.mouse.is_some_and(|m| app.on_text(m));
            unsafe { SetCursor(LoadCursorW(None, if text { IDC_IBEAM } else { IDC_ARROW }).ok()) };
            return Some(1);
        }
        WM_SIZE | WM_ACTIVATE | WM_EXITSIZEMOVE => {
            app.look();
            if message == WM_EXITSIZEMOVE {
                app.smooth();
            }
            app.refresh();
            return None;
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED => {
            app.ui.still = still();
            if let Some((_, canvas)) = &mut app.canvas {
                canvas.plain = high_contrast();
            }
            app.smooth();
            app.again();
            return None;
        }
        _ => return None,
    }
    app.refresh();
    Some(0)
}

// ---- The start

pub fn tell(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), NAME, MB_ICONERROR) };
}

/// This window's own folder, never kit's: `window` keeps where it was, `view` what the screens want to keep.
fn own_file(name: &str) -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty())?;
    Some(PathBuf::from(local).join("studio-kit").join(name))
}
fn write_own(name: &str, what: &[u8]) {
    if let Some(file) = own_file(name) {
        let _ = file.parent().map(std::fs::create_dir_all);
        // Without it the next start is as the first one: no reason to disturb.
        let _ = std::fs::write(file, what);
    }
}

fn save_place(hwnd: HWND) {
    const LONG: usize = size_of::<WINDOWPLACEMENT>();
    let mut place = WINDOWPLACEMENT { length: LONG as u32, ..Default::default() };
    if unsafe { GetWindowPlacement(hwnd, &mut place) }.is_ok() {
        // Only numbers, without gaps between them.
        let bytes: [u8; LONG] = unsafe { std::mem::transmute(place) };
        write_own("window", &bytes);
    }
}

/// When a file was written and how long it is: enough to tell one kit from another.
type Stamp = (SystemTime, u64);
fn stamp(file: impl AsRef<Path>) -> Option<Stamp> {
    let m = std::fs::metadata(file).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// The kit that lies where this program was started from, if it is another one by now. A file that runs can not be overwritten, only
/// renamed: Windows knows what it is called today.
fn newer() -> Option<Stamp> {
    let (mut name, mut long) = ([0; 1024], 1024);
    let to = PWSTR(name.as_mut_ptr());
    unsafe { QueryFullProcessImageNameW(GetCurrentProcess(), PROCESS_NAME_WIN32, to, &mut long) }
        .ok()?;
    let own = stamp(String::from_utf16_lossy(&name[..long as usize]))?;
    stamp(std::env::current_exe().ok()?).filter(|there| *there != own)
}

fn old_place() -> Option<WINDOWPLACEMENT> {
    const LONG: usize = size_of::<WINDOWPLACEMENT>();
    let bytes: [u8; LONG] = std::fs::read(own_file("window")?).ok()?.try_into().ok()?;
    let mut p: WINDOWPLACEMENT = unsafe { std::mem::transmute(bytes) };
    let r = p.rcNormalPosition;
    let sane = |a: i32, b: i32| (-100_000..100_000).contains(&a) && (a + 1..100_000).contains(&b);
    if !sane(r.left, r.right) || !sane(r.top, r.bottom) {
        return None;
    }
    let large = p.showCmd == SW_SHOWMAXIMIZED.0 as u32
        || p.showCmd == SW_SHOWMINIMIZED.0 as u32 && p.flags.contains(WPF_RESTORETOMAXIMIZED);
    p.length = LONG as u32;
    p.flags = Default::default();
    p.showCmd = if large { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL }.0 as u32;
    Some(p)
}

/// The part of the nearest screen that the taskbar leaves.
fn screen(hwnd: HWND) -> Option<RECT> {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut m) }
        .as_bool()
        .then_some(m.rcWork)
}

/// Shows the window where it was, or the first time in the middle; all of it on a screen that is there.
fn show(hwnd: HWND, instead: bool) -> Result<()> {
    unsafe {
        let mut old = old_place();
        if let Some(p) = &mut old {
            if instead && p.showCmd == SW_SHOWNORMAL.0 as u32 {
                p.showCmd = SW_SHOWNOACTIVATE.0 as u32;
            }
            SetWindowPlacement(hwnd, p)?;
        }
        if !IsZoomed(hwnd).as_bool()
            && let Some(s) = screen(hwnd)
        {
            // The scale is known only now that the window is on a display.
            let dpi = GetDpiForWindow(hwnd);
            let mut r = RECT::default();
            if old.is_some() {
                GetWindowRect(hwnd, &mut r)?;
            } else {
                let px = |v: f32| (v * dpi as f32 / 96.0) as i32;
                (r.right, r.bottom) = (px(SIZE.0), px(SIZE.1));
                let none = Default::default();
                AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, false, none, dpi)?;
            }
            // Windows' frame has an edge that nobody sees; that much may hang over.
            let over = if old.is_some() { 16 * dpi as i32 / 96 } else { 0 };
            let fit = |at: i32, long: i32, from: i32, to: i32| {
                let long = long.min(to - from + 2 * over);
                (at.min(to + over - long).max(from - over), long)
            };
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let (mut x, mut y) = (r.left, r.top);
            if old.is_none() {
                (x, y) = ((s.left + s.right - w) / 2, (s.top + s.bottom - h) / 2);
            }
            let ((x, w), (y, h)) = (fit(x, w, s.left, s.right), fit(y, h, s.top, s.bottom));
            if old.is_none() || (x, y, w, h) != (r.left, r.top, r.right - r.left, r.bottom - r.top)
            {
                SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE)?;
            }
        }
        if old.is_none() {
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        }
        Ok(())
    }
}

/// Whoever started it wants it minimised or without the focus: a shortcut can say so.
fn quiet() -> bool {
    let mut s = STARTUPINFOW::default();
    unsafe { GetStartupInfoW(&mut s) };
    let how = [SW_SHOWMINIMIZED, SW_SHOWNOACTIVATE, SW_MINIMIZE, SW_SHOWMINNOACTIVE, SW_SHOWNA];
    s.dwFlags.contains(STARTF_USESHOWWINDOW) && how.contains(&SHOW_WINDOW_CMD(s.wShowWindow.into()))
}

/// Brings the window of an earlier start to the front. False when there is none.
fn front() -> bool {
    unsafe {
        // It may be starting itself at this moment.
        for _ in 0..30 {
            if let Ok(hwnd) = FindWindowW(CLASS, None)
                && IsWindowVisible(hwnd).as_bool()
            {
                // Not waiting for it: it may hang.
                if IsIconic(hwnd).as_bool() {
                    let _ = ShowWindowAsync(hwnd, SW_RESTORE);
                }
                let _ = SetForegroundWindow(hwnd);
                return true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    }
}

/// The window of the kit before this one, that has called us (`renew`).
#[derive(Clone, Copy)]
struct Old(HWND, u32);
impl Old {
    fn named() -> Option<Old> {
        let name = std::env::var(INSTEAD).ok()?;
        // Not for the programs that the window starts. No other thread runs yet.
        unsafe { std::env::remove_var(INSTEAD) };
        let (hwnd, pid) = name.split_once(':')?;
        Some(Old(HWND(hwnd.parse::<isize>().ok()? as *mut c_void), pid.parse().ok()?))
    }
    /// It is there, and the very same: he may have closed it meanwhile.
    fn lives(&self) -> bool {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(self.0, Some(&mut pid)) != 0 && pid == self.1 }
    }
    /// Closes it and waits until its program is gone: it holds the phone's door. One that hangs would stay in front of us.
    fn end(self) {
        unsafe {
            let its = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, self.1);
            let _ = PostMessageW(Some(self.0), WM_CLOSE, WPARAM(0), LPARAM(0));
            if let Ok(its) = its {
                if WaitForSingleObject(its, 3000) == WAIT_TIMEOUT {
                    let _ = TerminateProcess(its, 1);
                }
                let _ = CloseHandle(its);
            }
        }
    }
}

pub fn run(home: PathBuf, count: bool) -> Result<()> {
    let done = stand(home, count);
    // However it ends, and before the program does: by then the threads of the drawing are gone, and whoever lets go of it waits forever.
    APP.set(None);
    done
}

fn stand(home: PathBuf, count: bool) -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Held until the program ends. The error is read at once, before another call sets its own.
        let one = CreateMutexW(None, false, w!("Local\\studio-kit"));
        let there = one.is_ok() && GetLastError() == ERROR_ALREADY_EXISTS;
        let old = Old::named();
        if there && old.is_none() && front() {
            return Ok(());
        }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let me = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(window),
            hInstance: me,
            hIcon: LoadIconW(Some(me), PCWSTR(1 as _)).unwrap_or_default(),
            hbrBackground: CreateSolidBrush(DARK),
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_thread());
        }
        let hwnd = CreateWindowExW(
            Default::default(),
            CLASS,
            NAME,
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            None,
            None,
            Some(me),
            None,
        )?;
        set_dwm(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
        // Windows 10 does not know this one; there the dark mode is all.
        set_dwm(hwnd, DWMWA_CAPTION_COLOR, DARK.0);

        let mut reader = Reader::new(home.clone());
        let mut ui = Ui::default();
        ui.still = still();
        if let Some(text) = own_file("view").and_then(|f| std::fs::read_to_string(f).ok()) {
            ui.keep(&text);
        }
        ui.take(reader.read(now(), zone(), None), now());
        let (to, player) = (hwnd.0 as isize, data::player_home(&home));
        // Never read here: the window does not wait for it.
        let second = reader.player(player.clone());
        let watch = [second, reader].map(|r| r.watch(zone, move |data| post(to, NEW_DATA, data)));
        APP.set(Some(App {
            hwnd,
            home: home.clone(),
            player,
            ui,
            watch,
            line: Line::new(home.clone(), None),
            live: live(to),
            lives: false,
            seen: Seen::Open,
            mouse: None,
            down: None,
            d2d: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
            fonts: Fonts::new()?,
            canvas: None,
            scene: Scene::default(),
            moving: false,
            marked: None,
            marking: false,
            drag: None,
            last: 0,
            alarm: None,
            busy: HashSet::new(),
            wanted: Vec::new(),
            films: HashMap::new(),
            told_rbx: 0,
            bad: HashSet::new(),
            ids: Vec::new(),
            next: 0,
            told: false,
            failed: None,
            drawn: 0,
            painted: 0,
            touched: 0,
            heir: None,
            count,
        }));

        // For Windows it is open, for the eye not before the first picture is on it: a hidden window would throw that picture away.
        set_dwm(hwnd, DWMWA_CLOAK, 1);
        show(hwnd, old.is_some())?;
        let _ = UpdateWindow(hwnd);
        if let Some(e) = with(|app| app.failed.take()).flatten() {
            return Err(e);
        }
        let _ = DwmFlush();
        if let Some(old) = old {
            // He has closed it just now, so he wants no window.
            if !old.lives() {
                return Ok(());
            }
            // Right behind it, and only then it goes: he sees no gap, and nothing jumps up.
            let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(hwnd, Some(old.0), 0, 0, 0, 0, how);
        }
        set_dwm(hwnd, DWMWA_CLOAK, 0);
        match old {
            Some(old) => old.end(),
            None if quiet() => {}
            None => drop(SetForegroundWindow(hwnd)),
        }
        // Only now: the window before this one held the same door.
        let line = Line::new(home, own_file("phone.json"));
        with(|app| {
            app.ui.phone = line.shown();
            app.line = line;
        });

        with(App::look);
        // Whoever comes to the front or goes may uncover the window: 3 to 23 are those events, none of them frequent.
        let (from, to) = (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND);
        let hook = SetWinEventHook(from, to, None, Some(other), 0, 0, WINEVENT_OUTOFCONTEXT);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            // Alt+Space opens the window's menu only with this.
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let _ = UnhookWinEvent(hook);
        Ok(())
    }
}

/// The same drawing into a picture file, with no window at all.
pub fn shot(home: PathBuf, file: &Path, page: &str, size: (f32, f32), scale: f32) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let (now, fonts) = (now(), Fonts::new()?);
        fonts.fit(scale)?;
        let mut ui = Ui::default();
        ui.still = true;
        let player = data::player_home(&home);
        let kit = Reader::new(home);
        let mut readers = [kit.player(player), kit];
        readers.iter_mut().for_each(|r| ui.take(r.read(now, zone(), None), now));
        if page.starts_with("player") {
            ui.guard(None, data::live(None));
        }
        // An open job has more to read.
        if let Some(Act::Open(job)) = ui.page(page, now) {
            readers.iter_mut().for_each(|r| ui.take(r.read(now, zone(), job), now));
        }
        let scene = scene(&mut ui, size, now, &fonts);

        let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let wic = imaging()?;
        let (w, h) = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
        let mut canvas = Canvas::new(&d2d, scale)?;
        // Not the display's smoothing: colour fringes are wrong on any other screen, and the design's pictures have none.
        canvas.on.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let map = |how| {
            let (size, how) =
                (D2D_SIZE_U { width: w, height: h }, canvas.sort(FORMAT.alphaMode, how));
            canvas.page.CreateBitmap(size, None, 0, &how)
        };
        let to = map(D2D1_BITMAP_OPTIONS_TARGET)?;
        let read = map(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)?;
        canvas.page.SetTarget(&to);
        for (key, _) in canvas.draw(&scene, &fonts, None)? {
            match read_picture(&key) {
                Ok(p) => canvas.keep(key, &p, false)?,
                Err(e) => eprintln!("kit & rbx interface: {}: {e}", key.0.display()),
            }
        }
        canvas.draw(&scene, &fonts, None)?;
        read.CopyFromBitmap(None, &to, None)?;
        let bits = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let all = std::slice::from_raw_parts(bits.bits, (bits.pitch * h) as usize);
        let map =
            wic.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppPBGRA, bits.pitch, all)?;

        let stream = wic.CreateStream()?;
        stream.InitializeFromFilename(&HSTRING::from(file), GENERIC_WRITE.0)?;
        let png = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        png.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        png.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or(E_FAIL)?;
        frame.Initialize(None)?;
        frame.SetSize(w, h)?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format)?;
        frame.WriteSource(&map, std::ptr::null())?;
        frame.Commit()?;
        png.Commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_tile_never_steps_back() {
        let one = |file: &str, at, w| -> Wanted { (file.into(), at, w, w, false) };
        let have = [one("a.jpg", 1, 9), one("b.jpg", 3, 9)];
        let find = |key: Wanted, under| stands_in(have.iter().zip(0..), &key, under);
        // a.jpg is new, and b.jpg lies under it: what a.jpg held before is older.
        assert_eq!(find(one("a.jpg", 5, 9), 3), None);
        // Nothing lies under it: better the one before than an empty field.
        assert_eq!(find(one("a.jpg", 5, 9), i64::MIN), Some(have[0].clone()));
        // The same picture in another size.
        assert_eq!(find(one("b.jpg", 3, 5), 1), Some(have[1].clone()));
    }
}
