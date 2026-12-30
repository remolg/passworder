//! Buzlu cam: çizildiği yerin arkasında o ana kadar ne varsa bulanıklaştırır.
use eframe::egui::{PaintCallback, Rect, Shape};
use eframe::egui_glow::CallbackFn;
use eframe::glow::{self, HasContext};
use std::sync::{Arc, OnceLock};

const KOSE: &str = "#version 330 core
out vec2 uv;
void main() { uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0); }";
/// Dörtte bire küçültülmüş görüntüden okunur: `s`, küçük görüntünün noktası cinsinden yayılma.
const RENK: &str = "#version 330 core
in vec2 uv; out vec4 c;
uniform sampler2D g; uniform vec2 n; uniform float s;
void main() {
    vec3 t = vec3(0.0); float w = 0.0; int r = int(ceil(s * 2.6));
    for (int y = -r; y <= r; y++) for (int x = -r; x <= r; x++) {
        float a = exp(-float(x * x + y * y) / (2.0 * s * s));
        t += a * textureLod(g, uv + vec2(x, y) * 4.0 / n, 2.0).rgb; w += a;
    }
    c = vec4(t / w, 1.0);
}";

struct Cam {
    program: glow::Program,
    bos: glow::VertexArray,
    doku: glow::Texture,
}

unsafe fn kur(gl: &glow::Context) -> Option<Cam> {
    unsafe {
        let program = gl.create_program().ok()?;
        for (tur, metin) in [(glow::VERTEX_SHADER, KOSE), (glow::FRAGMENT_SHADER, RENK)] {
            let s = gl.create_shader(tur).ok()?;
            gl.shader_source(s, metin);
            gl.compile_shader(s);
            gl.attach_shader(program, s);
            gl.delete_shader(s);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return None;
        }
        Some(Cam { program, bos: gl.create_vertex_array().ok()?, doku: gl.create_texture().ok()? })
    }
}

/// `r` bölgesinin arkasını `yayilma` nokta bulanıklaştırır. Ekran kartı yapamazsa düz `yedek` rengi kalır.
pub fn cam(r: Rect, yayilma: f32, yedek: [u8; 3]) -> Shape {
    static CAM: OnceLock<Option<Cam>> = OnceLock::new();
    let ciz = CallbackFn::new(move |b, p| unsafe {
        let gl = p.gl();
        let v = b.viewport_in_pixels();
        // Kayarken pencerenin dışında kalan bölüm kopyalanmaz
        let (x, y) = (v.left_px.max(0), v.from_bottom_px.max(0));
        let w = (v.left_px + v.width_px).min(b.screen_size_px[0] as i32) - x;
        let h = (v.from_bottom_px + v.height_px).min(b.screen_size_px[1] as i32) - y;
        if w <= 0 || h <= 0 {
            return;
        }
        gl.viewport(x, y, w, h);
        let Some(c) = CAM.get_or_init(|| kur(gl)) else {
            let [r, g, b] = yedek.map(|k| f32::from(k) / 255.0);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(x, y, w, h);
            gl.clear_color(r, g, b, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            return;
        };
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(c.doku));
        gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGB8, x, y, w, h, 0);
        for (ad, deger) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_NEAREST),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::MIRRORED_REPEAT),
            (glow::TEXTURE_WRAP_T, glow::MIRRORED_REPEAT),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, ad, deger as i32);
        }
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.disable(glow::BLEND);
        gl.use_program(Some(c.program));
        gl.uniform_2_f32(gl.get_uniform_location(c.program, "n").as_ref(), w as f32, h as f32);
        gl.uniform_1_f32(gl.get_uniform_location(c.program, "s").as_ref(), (yayilma * b.pixels_per_point / 4.0).max(0.5));
        gl.bind_vertex_array(Some(c.bos));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    });
    Shape::Callback(PaintCallback { rect: r, callback: Arc::new(ciz) })
}
