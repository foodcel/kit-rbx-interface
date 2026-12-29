//! Draws the Town's `World` with Direct3D 11 into a picture that Direct2D puts on the page (world.hlsl).
use crate::op::{Solid, World};
use std::ffi::c_void;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::*;

/// The graphics card, or Windows' own drawing where it has none that can.
pub fn device() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let of = |kind| unsafe {
        let (mut dev, mut ctx) = (None, None);
        let how = D3D11_CREATE_DEVICE_BGRA_SUPPORT
            | D3D11_CREATE_DEVICE_SINGLETHREADED
            | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
        let (none, levels) = (HMODULE::default(), [D3D_FEATURE_LEVEL_11_0]);
        let (dev_, ctx_) = (Some(&raw mut dev), Some(&raw mut ctx));
        D3D11CreateDevice(
            None,
            kind,
            none,
            how,
            Some(&levels),
            D3D11_SDK_VERSION,
            dev_,
            None,
            ctx_,
        )?;
        Ok((made(dev)?, made(ctx)?))
    };
    of(D3D_DRIVER_TYPE_HARDWARE).or_else(|_: Error| of(D3D_DRIVER_TYPE_WARP))
}
fn made<T>(got: Option<T>) -> Result<T> {
    got.ok_or_else(|| Error::from_hresult(windows::Win32::Foundation::E_FAIL))
}

/// A corner of a shape, as world.hlsl has it: which corner of the block, the way out of it, how high.
type Corner = [f32; 5];
/// The shapes one after the other, and where each begins.
fn shapes() -> (Vec<Corner>, [u32; 4]) {
    let mut all: Vec<Corner> = vec![];
    // A block: around it, four corners of so many steps; then its top and its foot.
    const STEPS: usize = 5;
    let ring: Vec<[f32; 4]> = (0..4 * STEPS)
        .map(|i| {
            let (side, step) = (i / STEPS, (i % STEPS) as f32 / (STEPS - 1) as f32);
            let (y, x) = ((side as f32 + step) * std::f32::consts::FRAC_PI_2).sin_cos();
            let corner = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]][side];
            [corner[0], corner[1], x, y]
        })
        .collect();
    let at = |i: usize, up: f32| {
        let [a, b, x, y] = ring[i % ring.len()];
        [a, b, x, y, up]
    };
    for i in 0..ring.len() {
        let (a, b, c, d) = (at(i, 0.0), at(i + 1, 0.0), at(i, 1.0), at(i + 1, 1.0));
        all.extend([a, b, d, a, d, c]);
        if i > 0 {
            all.extend([1.0, 0.0].map(|up| [at(0, up), at(i, up), at(i + 1, up)]).as_flattened());
        }
    }
    let ball = all.len() as u32;
    // Twenty triangles, each cut into four.
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let p: Vec<[f32; 3]> = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .map(unit)
    .to_vec();
    let faces = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for f in faces {
        let [a, b, c] = f.map(|i: usize| p[i]);
        let half = |a: [f32; 3], b: [f32; 3]| unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
        let (ab, bc, ca) = (half(a, b), half(b, c), half(c, a));
        for [x, y, z] in [a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca] {
            all.push([0.0, 0.0, x, y, z / 2.0 + 0.5]);
        }
    }
    let flat = all.len() as u32;
    let (a, b, c, d) = ([-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]);
    all.extend([a, b, c, a, c, d].map(|[x, y]| [x, y, 0.0, 0.0, 0.0]));
    let end = all.len() as u32;
    (all, [0, ball, flat, end])
}
fn unit([x, y, z]: [f32; 3]) -> [f32; 3] {
    let l = (x * x + y * y + z * z).sqrt();
    [x / l, y / l, z / l]
}

#[repr(C)]
struct Frame {
    sun: [[f32; 4]; 4],
    from: [f32; 4],
    light: [f32; 4],
    fog: [f32; 4],
}
/// Dots of the sun's picture along each side.
const SHADE: u32 = 2048;
const COLOR: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;

/// All that stays on the graphics card.
pub struct Stage {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    solid: ID3D11PixelShader,
    flat: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    corners: ID3D11Buffer,
    begins: [u32; 4],
    /// The things of this picture, and for how many there is room.
    things: Option<(ID3D11Buffer, usize)>,
    pass: ID3D11Buffer,
    frame: ID3D11Buffer,
    near: ID3D11SamplerState,
    blend: ID3D11BlendState,
    /// Flat things hide nothing.
    over: ID3D11DepthStencilState,
    both: ID3D11RasterizerState,
    casts: ID3D11RasterizerState,
    shade: (ID3D11DepthStencilView, ID3D11ShaderResourceView),
    screen: Option<Screen>,
}
struct Screen {
    size: (u32, u32),
    /// Four dots for each of the screen's.
    fine: ID3D11Texture2D,
    to: ID3D11RenderTargetView,
    depth: ID3D11DepthStencilView,
    out: ID3D11Texture2D,
}

fn texture(
    dev: &ID3D11Device,
    (w, h): (u32, u32),
    format: DXGI_FORMAT,
    fine: u32,
    bind: D3D11_BIND_FLAG,
) -> Result<ID3D11Texture2D> {
    let how = D3D11_TEXTURE2D_DESC {
        Width: w,
        Height: h,
        MipLevels: 1,
        ArraySize: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: fine, Quality: 0 },
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let mut t = None;
    unsafe { dev.CreateTexture2D(&how, None, Some(&mut t))? };
    made(t)
}
fn buffer(
    dev: &ID3D11Device,
    long: usize,
    bind: D3D11_BIND_FLAG,
    changes: bool,
    full: Option<*const c_void>,
) -> Result<ID3D11Buffer> {
    let how = D3D11_BUFFER_DESC {
        ByteWidth: long as u32,
        Usage: if changes { D3D11_USAGE_DYNAMIC } else { D3D11_USAGE_DEFAULT },
        BindFlags: bind.0 as u32,
        CPUAccessFlags: if changes { D3D11_CPU_ACCESS_WRITE.0 as u32 } else { 0 },
        ..Default::default()
    };
    let with = full.map(|p| D3D11_SUBRESOURCE_DATA { pSysMem: p, ..Default::default() });
    let mut b = None;
    unsafe {
        dev.CreateBuffer(&how, with.as_ref().map(|w| w as *const _), Some(&mut b))?;
    }
    made(b)
}

impl Stage {
    pub fn new(dev: &ID3D11Device, ctx: &ID3D11DeviceContext) -> Result<Self> {
        let place = include_bytes!(concat!(env!("OUT_DIR"), "/place.cso"));
        let solid_ = include_bytes!(concat!(env!("OUT_DIR"), "/solid.cso"));
        let flat_ = include_bytes!(concat!(env!("OUT_DIR"), "/flat_.cso"));
        let (corners, begins) = shapes();
        let float = [
            DXGI_FORMAT_R32_FLOAT,
            DXGI_FORMAT_R32G32_FLOAT,
            DXGI_FORMAT_UNKNOWN,
            DXGI_FORMAT_R32G32B32A32_FLOAT,
        ];
        let part = |name: PCSTR, n: usize, at: u32, of_thing: bool| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: name,
            Format: float[n - 1],
            InputSlot: of_thing as u32,
            AlignedByteOffset: at,
            InputSlotClass: if of_thing {
                D3D11_INPUT_PER_INSTANCE_DATA
            } else {
                D3D11_INPUT_PER_VERTEX_DATA
            },
            InstanceDataStepRate: of_thing as u32,
            ..Default::default()
        };
        let parts = [
            part(s!("CORNER"), 2, 0, false),
            part(s!("WAY"), 2, 8, false),
            part(s!("UP"), 1, 16, false),
            part(s!("AT"), 4, 0, true),
            part(s!("SIZE"), 4, 16, true),
            part(s!("COLOR"), 4, 32, true),
            part(s!("MORE"), 4, 48, true),
        ];
        unsafe {
            let (mut vs, mut solid, mut flat, mut layout) = (None, None, None, None);
            dev.CreateVertexShader(place, None, Some(&mut vs))?;
            dev.CreatePixelShader(solid_, None, Some(&mut solid))?;
            dev.CreatePixelShader(flat_, None, Some(&mut flat))?;
            dev.CreateInputLayout(&parts, place, Some(&mut layout))?;

            let (mut near, mut blend, mut over) = (None, None, None);
            let how = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                ComparisonFunc: D3D11_COMPARISON_LESS_EQUAL,
                ..Default::default()
            };
            dev.CreateSamplerState(&how, Some(&mut near))?;
            let mut how = D3D11_BLEND_DESC::default();
            how.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_SRC_ALPHA,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ZERO,
                DestBlendAlpha: D3D11_BLEND_ONE,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            dev.CreateBlendState(&how, Some(&mut blend))?;
            let how = D3D11_DEPTH_STENCIL_DESC {
                DepthEnable: true.into(),
                DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ZERO,
                DepthFunc: D3D11_COMPARISON_LESS_EQUAL,
                ..Default::default()
            };
            dev.CreateDepthStencilState(&how, Some(&mut over))?;
            let raster = |bias: i32, slope: f32, cut: bool| {
                let how = D3D11_RASTERIZER_DESC {
                    FillMode: D3D11_FILL_SOLID,
                    CullMode: D3D11_CULL_NONE,
                    DepthBias: bias,
                    SlopeScaledDepthBias: slope,
                    DepthClipEnable: cut.into(),
                    MultisampleEnable: true.into(),
                    ..Default::default()
                };
                let mut r = None;
                dev.CreateRasterizerState(&how, Some(&mut r))?;
                made(r)
            };

            let bind = D3D11_BIND_DEPTH_STENCIL | D3D11_BIND_SHADER_RESOURCE;
            let map = texture(dev, (SHADE, SHADE), DXGI_FORMAT_R32_TYPELESS, 1, bind)?;
            let (mut write, mut read) = (None, None);
            let how = D3D11_DEPTH_STENCIL_VIEW_DESC {
                Format: DXGI_FORMAT_D32_FLOAT,
                ViewDimension: D3D11_DSV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            dev.CreateDepthStencilView(&map, Some(&how), Some(&mut write))?;
            let how = D3D11_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_R32_FLOAT,
                ViewDimension: D3D_SRV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1 },
                },
            };
            dev.CreateShaderResourceView(&map, Some(&how), Some(&mut read))?;

            let consts = |long| buffer(dev, long, D3D11_BIND_CONSTANT_BUFFER, false, None);
            Ok(Stage {
                vs: made(vs)?,
                solid: made(solid)?,
                flat: made(flat)?,
                layout: made(layout)?,
                corners: buffer(
                    dev,
                    size_of_val(&corners[..]),
                    D3D11_BIND_VERTEX_BUFFER,
                    false,
                    Some(corners.as_ptr().cast()),
                )?,
                begins,
                things: None,
                pass: consts(64)?,
                frame: consts(size_of::<Frame>())?,
                near: made(near)?,
                blend: made(blend)?,
                over: made(over)?,
                both: raster(0, 0.0, true)?,
                casts: raster(400, 1.8, false)?,
                shade: (made(write)?, made(read)?),
                screen: None,
                dev: dev.clone(),
                ctx: ctx.clone(),
            })
        }
    }

    /// Gives back the picture, and whether it is another one than the last time.
    pub fn draw(&mut self, w: &World, size: (u32, u32)) -> Result<(ID3D11Texture2D, bool)> {
        let new = self.screen.as_ref().is_none_or(|s| s.size != size);
        if new {
            self.screen = None;
            let levels = unsafe { self.dev.CheckMultisampleQualityLevels(COLOR, 4) };
            let fine = if levels.is_ok_and(|n| n > 0) { 4 } else { 1 };
            let color = texture(&self.dev, size, COLOR, fine, D3D11_BIND_RENDER_TARGET)?;
            let deep = D3D11_BIND_DEPTH_STENCIL;
            let depth = texture(&self.dev, size, DXGI_FORMAT_D32_FLOAT, fine, deep)?;
            let bind = D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE;
            let out = texture(&self.dev, size, COLOR, 1, bind)?;
            let (mut to, mut under) = (None, None);
            unsafe {
                self.dev.CreateRenderTargetView(&color, None, Some(&mut to))?;
                self.dev.CreateDepthStencilView(&depth, None, Some(&mut under))?;
            }
            let (to, depth) = (made(to)?, made(under)?);
            self.screen = Some(Screen { size, fine: color, to, depth, out });
        }
        let all = [&w.blocks, &w.balls, &w.flats];
        let many: usize = all.iter().map(|a| a.len()).sum();
        if self.things.as_ref().is_none_or(|t| t.1 < many) {
            let room = many.next_power_of_two().max(1024);
            let long = room * size_of::<Solid>();
            let b = buffer(&self.dev, long, D3D11_BIND_VERTEX_BUFFER, true, None)?;
            self.things = Some((b, room));
        }
        let (Some((things, _)), Some(screen), ctx) = (&self.things, &self.screen, &self.ctx) else {
            return Err(windows::Win32::Foundation::E_FAIL.into());
        };
        // What the sun sees: a square around the middle of the picture. It moves by whole dots, or the shadows would crawl.
        let l = unit(w.light);
        let (r, wide) = (w.sun.1, 2.0 * w.sun.1 / SHADE as f32);
        let side = unit([l[1], -l[0], 0.0]);
        let up = [-l[2] * side[1], l[2] * side[0], l[0] * side[1] - l[1] * side[0]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let whole = |v: f32| (v / wide).round() * wide;
        let c = w.sun.0;
        let (a, b, d) = (whole(dot(c, side)), whole(dot(c, up)), dot(c, l));
        let deep = 2.0 * r + 40.0;
        let sun = [
            [side[0] / r, up[0] / r, -l[0] / deep, 0.0],
            [side[1] / r, up[1] / r, -l[1] / deep, 0.0],
            [side[2] / r, up[2] / r, -l[2] / deep, 0.0],
            [-a / r, -b / r, d / deep + 0.5, 1.0],
        ];
        let four = |[x, y, z]: [f32; 3], w: f32| [x, y, z, w];
        let frame = Frame {
            sun,
            from: four(w.from, w.time),
            light: four(l, wide),
            fog: four(w.fog.0, w.fog.1),
        };
        let port = |w: u32, h: u32| {
            [D3D11_VIEWPORT {
                Width: w as f32,
                Height: h as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]
        };
        unsafe {
            let mut to = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(things, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut to))?;
            let mut at: *mut Solid = to.pData.cast();
            for part in all {
                std::ptr::copy_nonoverlapping(part.as_ptr(), at, part.len());
                at = at.add(part.len());
            }
            ctx.Unmap(things, 0);
            let put = |b: &ID3D11Buffer, what: *const c_void| {
                ctx.UpdateSubresource(b, 0, None, what, 0, 0);
            };
            put(&self.frame, (&raw const frame).cast());
            put(&self.pass, (&raw const sun).cast());
            let slots = [Some(self.corners.clone()), Some(things.clone())];
            let steps = [size_of::<Corner>() as u32, size_of::<Solid>() as u32];
            ctx.IASetVertexBuffers(
                0,
                2,
                Some(slots.as_ptr()),
                Some(steps.as_ptr()),
                Some([0, 0].as_ptr()),
            );
            ctx.IASetInputLayout(&self.layout);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.VSSetShader(&self.vs, None);
            let consts = [Some(self.pass.clone()), Some(self.frame.clone())];
            ctx.VSSetConstantBuffers(0, Some(&consts));
            ctx.PSSetConstantBuffers(0, Some(&consts));
            let draw = |shape: usize| {
                let first: usize = all[..shape].iter().map(|a| a.len()).sum();
                let (from, to) = (self.begins[shape], self.begins[shape + 1]);
                if !all[shape].is_empty() {
                    ctx.DrawInstanced(to - from, all[shape].len() as u32, from, first as u32);
                }
            };

            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.ClearDepthStencilView(&self.shade.0, D3D11_CLEAR_DEPTH.0 as u32, 1.0, 0);
            ctx.OMSetRenderTargets(None, &self.shade.0);
            ctx.OMSetDepthStencilState(None, 0);
            ctx.RSSetViewports(Some(&port(SHADE, SHADE)));
            ctx.RSSetState(&self.casts);
            ctx.PSSetShader(None, None);
            draw(0);
            draw(1);

            put(&self.pass, w.eye.as_ptr().cast());
            ctx.ClearRenderTargetView(&screen.to, &four(w.fog.0, 1.0));
            ctx.ClearDepthStencilView(&screen.depth, D3D11_CLEAR_DEPTH.0 as u32, 1.0, 0);
            ctx.OMSetRenderTargets(Some(&[Some(screen.to.clone())]), &screen.depth);
            ctx.RSSetViewports(Some(&port(size.0, size.1)));
            ctx.RSSetState(&self.both);
            ctx.PSSetShaderResources(0, Some(&[Some(self.shade.1.clone())]));
            ctx.PSSetSamplers(0, Some(&[Some(self.near.clone())]));
            ctx.OMSetBlendState(None, None, !0);
            ctx.PSSetShader(&self.solid, None);
            draw(0);
            draw(1);
            ctx.OMSetDepthStencilState(&self.over, 0);
            ctx.OMSetBlendState(&self.blend, None, !0);
            ctx.PSSetShader(&self.flat, None);
            draw(2);

            ctx.ResolveSubresource(&screen.out, 0, &screen.fine, 0, COLOR);
            // Direct2D goes on with the same card: nothing of ours stays set.
            ctx.ClearState();
        }
        Ok((screen.out.clone(), new))
    }
}
