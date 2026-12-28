//! Optional ordered premultiplied layers, compiled only on first use.
//! The caller computes all poses and retains an equivalent CPU draw path.
use super::*;
use std::sync::{Arc, Weak};

pub struct Decal {
    pub pixels: Arc<Vec<u32>>,
    pub width: usize,
    pub at: [f32; 2],
    pub zoom: f32,
    pub transform: Transform,
}

pub enum Transform {
    Flat,
    Bend {
        root: [f32; 2],
        amplitude: [f32; 2],
        sway: f32,
        tip: f32,
    },
    Rotate {
        pivot: [f32; 2],
        angle: f32,
        projection: f32,
        // A displacement and receiver for the shadow pass.
        shadow: Option<(Arc<Vec<u32>>, usize, [f32; 2])>,
    },
}

const QUAD: &CStr = c"#version 330 core
uniform vec4 data[6];
out vec2 logical;
void main(){
    vec2 uv=vec2(gl_VertexID & 1,gl_VertexID >> 1);
    logical=data[1].xy+data[1].zw*uv;
    gl_Position=vec4(data[0].xy+logical*data[0].zw,0,1);
}";

const SAMPLE: &CStr = c"#version 330 core
uniform vec4 data[6];
uniform sampler2D ink;
uniform sampler2D receiver;
in vec2 logical;
out vec4 color;
void main(){
    vec2 p=floor(logical)+0.5;
    if(any(lessThan(p,vec2(0))) || any(greaterThanEqual(p,data[5].xy))) discard;
    vec2 size=textureSize(ink,0);
    float zoom=data[2].z;
    int mode=int(data[2].w);
    vec2 q=(p-data[2].xy)/zoom;
    vec2 anchor=data[3].xy;
    if (mode==1){
        vec2 s=(q-0.5-anchor)/max(anchor,size-anchor);
        vec2 weight=s*s;
        float flex=data[4].x*max(weight.x,0.52*weight.y)
            + data[4].y*(0.17*sin(9.0*s.x)*weight.x+0.35*weight.y);
        q-=flex*data[3].zw;
        if(data[2].y==0.0) q.y=max(q.y,0.5);
        if(data[2].x==0.0) q.x=max(q.x,0.5);
        if(data[2].y+size.y*zoom>=data[5].y) q.y=min(q.y,size.y-0.5);
        if(data[2].x+size.x*zoom>=data[5].x) q.x=min(q.x,size.x-0.5);
    }else if(mode>=2){
        vec2 d=q-anchor;
        q=anchor+vec2(dot(data[4].xy,d),dot(data[4].zw,d));
    }
    color=texture(ink,q/size);
    if(mode==3){
        vec2 uv=(p-data[3].zw)/zoom/textureSize(receiver,0);
        float a=color.a*texture(receiver,uv).a*(255.0/900.0);
        color=vec4(vec3(53,31,56)/255.0,1.0)*a;
    }else if(mode==1){
        float shade=(114.0/255.0)*max(0.0,1.0-floor(p.x)/(data[5].x*0.53));
        color.rgb=mix(color.rgb,vec3(16,19,50)*color.a/255.0,shade);
    }
}";

#[derive(Default)]
struct Cache {
    texture: u32,
    source: Weak<Vec<u32>>,
    width: usize,
}

impl Cache {
    fn bind(&mut self, g: &Gl, pixels: &Arc<Vec<u32>>, width: usize, unit: u32) -> bool {
        if width == 0
            || width > 4096
            || pixels.is_empty()
            || !pixels.len().is_multiple_of(width)
            || pixels.len() / width > 4096
        {
            return false;
        }
        // SAFETY: upload only complete, tightly packed BGRA rows. The
        // caller keeps the immutable pixel allocation alive during upload.
        unsafe {
            (g.glActiveTexture)(0x84c0 + unit);
            if self.texture == 0 {
                (g.glGenTextures)(1, &mut self.texture);
                (g.glBindTexture)(TEXTURE, self.texture);
                for param in [0x2800, 0x2801] {
                    (g.glTexParameteri)(TEXTURE, param, 0x2601);
                }
                for param in [0x2802, 0x2803] {
                    (g.glTexParameteri)(TEXTURE, param, 0x812d);
                } // transparent border
            } else {
                (g.glBindTexture)(TEXTURE, self.texture);
            }
            // A weak reference prevents address reuse. Arc::make_mut
            // invalidates this identity even for a uniquely owned edit.
            if self.source.as_ptr() != Arc::as_ptr(pixels) || self.width != width {
                (g.glTexImage2D)(
                    TEXTURE,
                    0,
                    0x8058,
                    width as i32,
                    (pixels.len() / width) as i32,
                    0,
                    BGRA,
                    BYTE,
                    pixels.as_ptr().cast(),
                );
                self.source = Arc::downgrade(pixels);
                self.width = width;
            }
        }
        true
    }
}

pub(super) struct Compositor {
    program: u32,
    uniform: i32,
    slots: Vec<Cache>,
}

impl Compositor {
    pub fn new(g: &Gl) -> Result<Self> {
        let program = link(g, QUAD, SAMPLE)?;
        // SAFETY: all names are static C strings in the linked program.
        let uniform = unsafe {
            (g.glUseProgram)(program);
            (g.glUniform1i)((g.glGetUniformLocation)(program, c"ink".as_ptr()), 2);
            (g.glUniform1i)((g.glGetUniformLocation)(program, c"receiver".as_ptr()), 3);
            (g.glGetUniformLocation)(program, c"data[0]".as_ptr())
        };
        if uniform < 0 {
            return Err("missing layer uniforms".into());
        }
        Ok(Self {
            program,
            uniform,
            slots: vec![],
        })
    }

    pub fn clear(&mut self, g: &Gl) {
        for slot in self.slots.drain(..) {
            // SAFETY: this context owns these texture names.
            unsafe { (g.glDeleteTextures)(1, &slot.texture) }
        }
    }

    pub fn draw(
        &mut self,
        g: &Gl,
        layers: &[Decal],
        view: [i32; 4],
        source: (usize, usize),
        window: (usize, usize),
    ) -> bool {
        if layers.len() > 129 {
            return false;
        }
        if self.slots.len() != layers.len() * 2 {
            self.clear(g);
            self.slots.resize_with(layers.len() * 2, Cache::default);
        }
        let [x, y, w, h] = view.map(|v| v as f32);
        let (sx, sy) = (source.0 as f32, source.1 as f32);
        let (wx, wy) = (2. / window.0 as f32, 2. / window.1 as f32);
        let clip = [wx * x - 1., wy * y - 1., wx * w / sx, -wy * h / sy];
        // SAFETY: the caller holds this context current with its empty
        // VAO bound. Each draw uses six complete vec4s and gl_VertexID.
        unsafe {
            (g.glUseProgram)(self.program);
            (g.glEnable)(0x0be2);
            (g.glBlendFunc)(1, 0x0303); // ONE, ONE_MINUS_SRC_ALPHA
            let ok = layers
                .iter()
                .zip(self.slots.as_chunks_mut::<2>().0)
                .all(|(layer, slot)| {
                    if !slot[0].bind(g, &layer.pixels, layer.width, 2) {
                        return false;
                    }
                    let [l, t] = layer.at;
                    let z = layer.zoom;
                    let w = layer.width as f32;
                    let h = (layer.pixels.len() / layer.width) as f32;
                    let mut data = [
                        clip,
                        [l, t, w * z, h * z],
                        [l, t, z, 0.],
                        [0.; 4],
                        [0.; 4],
                        [sx, sy, 0., 0.],
                    ];
                    match &layer.transform {
                        Transform::Flat => {}
                        Transform::Bend {
                            root,
                            amplitude,
                            sway,
                            tip,
                        } => {
                            let pad = 2. * amplitude[0].abs().max(amplitude[1].abs()) + 1.;
                            data[1] = [
                                l - pad * z,
                                t - pad * z,
                                (w + 2. * pad) * z,
                                (h + 2. * pad) * z,
                            ];
                            data[2][3] = 1.;
                            data[3] = [root[0], root[1], amplitude[0], amplitude[1]];
                            data[4] = [*sway, *tip, 0., 0.];
                        }
                        Transform::Rotate {
                            pivot,
                            angle,
                            projection,
                            shadow,
                        } => {
                            let [a, b] = *pivot;
                            let radius = (a.max(w - a) / projection).hypot(b.max(h - b)) * z;
                            let (s, c) = angle.sin_cos();
                            data[1] = [
                                l + a * z - radius,
                                t + b * z - radius,
                                2. * radius,
                                2. * radius,
                            ];
                            data[2][3] = 2.;
                            data[3] = [a, b, 0., 0.];
                            data[4] = [c, s * projection, -s / projection, c];
                            if let Some((mask, width, at)) = shadow {
                                if !slot[1].bind(g, mask, *width, 3) {
                                    return false;
                                }
                                data[2][3] = 3.;
                                data[3][2..].copy_from_slice(at);
                            }
                        }
                    }
                    (g.glUniform4fv)(self.uniform, 6, data.as_ptr().cast());
                    (g.glDrawArrays)(5, 0, 4);
                    true
                });
            (g.glDisable)(0x0be2);
            (g.glActiveTexture)(0x84c0);
            ok
        }
    }
}
