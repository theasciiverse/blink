// blink's textures on the graphics card: the same as the closures in
// set.rs (wood, city, screen_surface, the key legends, the cursor), which
// stay the reference. Each frame's numbers come from set::world through
// World::film_data; `param` is where a material's numbers start.

const TEX_WOOD: u32 = 1u;
const TEX_CITY: u32 = 2u;
const TEX_SCREEN: u32 = 3u;
const TEX_LEGEND: u32 = 4u;
const TEX_CURSOR: u32 = 5u;

const TAG_TEXT: i32 = 2; // cine::tag::TEXT
const TAG_SCREEN: i32 = 3; // cine::tag::SCREEN

fn fv3(i: u32) -> vec3f { return vec3f(film(i), film(i + 1u), film(i + 2u)); }

/// timeline::hash1: util.hash1 bit for bit, on the low 32 bits.
fn hash1(n: u32) -> f32 {
    var x = n;
    x = (x ^ 61u) ^ (x >> 16u);
    x = x + (x << 3u);
    x ^= x >> 4u;
    x = x * 0x27D4EB2Du;
    x ^= x >> 15u;
    return f32(x) / 4294967296.0;
}

fn ifloor(x: f32) -> u32 { return bitcast<u32>(i32(floor(x))); }

fn wood(p: vec3f) -> vec3f {
    let s = sin(p.y * 14.0 * 3.2 + 2.0 * sin(p.x * 1.7) + 0.6 * sin(p.x * 9.0 + p.y * 30.0)) * 0.5 + 0.5;
    return mix(vec3f(0.045, 0.022, 0.010), vec3f(0.16, 0.085, 0.038), s * s);
}

fn city(p: vec3f) -> vec3f {
    let x = p.x;
    let z = p.z;
    let col = ifloor(x / 4.0);
    let height = 4.0 + 22.0 * hash1(col * 131u + 7u) + select(0.0, 14.0, hash1(col * 17u) > 0.8);
    if z > height { return vec3f(0.030, 0.018, 0.014); }
    let fx = x / 1.3;
    let fz = z / 1.7;
    let ix = ifloor(fx);
    let iz = ifloor(fz);
    let uu = fx - floor(fx);
    let vv = fz - floor(fz);
    let edge = (x / 4.0 - floor(x / 4.0)) < 0.06;
    let lit = hash1(ix * 7919u + iz * 104729u) < 0.33 && uu > 0.2 && uu < 0.8 && vv > 0.25 && vv < 0.75 && !edge;
    if lit {
        let warm = hash1(ix * 31u + iz * 977u) < 0.75;
        let k = 0.6 + 1.2 * hash1(ix * 53u + iz * 13u);
        return select(vec3f(0.62, 0.75, 1.0), vec3f(1.0, 0.72, 0.42), warm) * k;
    }
    return vec3f(0.004, 0.004, 0.005);
}

// the screen's numbers, in the order set::screen_data writes them
fn screen(b: u32, p: vec3f, s: ptr<function, Surf>) {
    let q = p - fv3(b);
    let x = dot(q, fv3(b + 3u));
    let y = dot(q, fv3(b + 6u));
    let term_x0 = film(b + 9u);
    let term_y0 = film(b + 10u);
    let char_w = film(b + 11u);
    let line_h = film(b + 12u);
    var emit = fv3(b + 25u);
    var glyph = 0u;
    var tag = TAG_SCREEN;
    let colf = (x - term_x0) / char_w;
    let rowf = (term_y0 + 0.8 * line_h - y) / line_h;
    let cols = i32(film(b + 28u));
    let rows = i32(film(b + 29u));
    let col = i32(floor(colf));
    let row = i32(floor(rowf));
    if col >= 0 && row >= 0 && col < cols && row < rows {
        let cb = b + 30u + u32(row * cols + col) * 4u;
        let ch = u32(film(cb));
        if ch != 0u {
            let cov = font_cov(ch, colf - floor(colf), rowf - floor(rowf));
            emit = mix(emit, fv3(cb + 1u), cov);
            glyph = font_char(ch);
            if cov > 0.3 { tag = TAG_TEXT; }
        }
    }
    // the block cursor, in front of the text
    let glow = film(b + 13u);
    if glow > 0.0 && abs(x - film(b + 14u)) <= film(b + 16u) && abs(y - film(b + 15u)) <= film(b + 17u) {
        emit = fv3(b + 18u);
        glyph = 0x2588u;
        tag = TAG_TEXT;
    }
    // LCD pressure ripple: rainbow rings
    let rg = film(b + 21u);
    if rg > 0.0 {
        let half = 0.025 * film(b + 22u);
        let dd = sqrt((x - film(b + 23u)) * (x - film(b + 23u)) + (y - film(b + 24u)) * (y - film(b + 24u))) / (2.0 * half);
        if dd < 0.5 {
            let ring = sin(dd * 60.0) * clamp(1.0 - dd * 2.0, 0.0, 1.0);
            let k = fract(dd * 6.0);
            let c0 = vec3f(1.0, 0.1, 0.4);
            let c1 = vec3f(0.2, 1.0, 0.4);
            let c2 = vec3f(0.2, 0.4, 1.0);
            var c = c0;
            if k <= 0.33 { c = mix(c0, c1, k / 0.33); } else if k <= 0.66 { c = mix(c1, c2, (k - 0.33) / 0.33); } else { c = mix(c2, c0, (k - 0.66) / 0.34); }
            emit += c * abs(ring) * rg * 0.35;
        }
    }
    (*s).emit = emit;
    (*s).albedo = vec3f(0.0);
    (*s).glyph = glyph;
    (*s).tag = tag;
}

// a key's legend: kx, ky, advance, baseline, character, glow, single
fn legend(b: u32, p: vec3f, n: vec3f, s: ptr<function, Surf>) {
    let cap = vec3f(0.010, 0.010, 0.011);
    (*s).albedo = cap;
    (*s).emit = vec3f(0.0);
    if film(b + 6u) == 0.0 || n.z < 0.5 { return; }
    let adv = film(b + 2u);
    let hcell = 2.0 * adv;
    let uu = (p.x - (film(b) - adv / 2.0)) / adv;
    let vv = (film(b + 3u) + 0.8 * hcell - p.y) / hcell;
    var cov = 0.0;
    if uu >= 0.0 && uu < 1.0 && vv >= 0.0 && vv < 1.0 { cov = font_cov(u32(film(b + 4u)), uu, vv); }
    (*s).albedo = mix(cap, vec3f(0.32, 0.33, 0.34), cov);
    (*s).emit = vec3f(1.0, 0.96, 0.90) * 6.0 * film(b + 5u) * cov;
}

fn cursor_ramp(n: vec3f, v: vec3f) -> vec3f {
    let facing = clamp(dot(n, v), 0.0, 1.0);
    var c: vec3f;
    if facing < 0.55 { c = mix(vec3f(1.0), vec3f(0.80, 1.0, 0.92), facing / 0.55); } else { c = mix(vec3f(0.80, 1.0, 0.92), vec3f(0.45, 1.0, 0.78), (facing - 0.55) / 0.45); }
    return c * 0.8;
}

fn film_tex(id: u32, param: u32, p: vec3f, uv: vec2f, n: vec3f, v: vec3f, s: ptr<function, Surf>) {
    switch id {
        case TEX_WOOD: { (*s).albedo = wood(p); (*s).emit = vec3f(0.0); }
        case TEX_CITY: { (*s).albedo = vec3f(0.0); (*s).emit = city(p) * film(param); }
        case TEX_SCREEN: { screen(param, p, s); }
        case TEX_LEGEND: { legend(param, p, n, s); }
        case TEX_CURSOR: { (*s).albedo = vec3f(0.0); (*s).emit = cursor_ramp(n, v); }
        default: {}
    }
}
