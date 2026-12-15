// blink's textures on the graphics card: the same as the closures in
// set.rs (wood, screen_surface, the key legends, the cursor), city.rs (the
// facades, the sky, the neon signs) and title.rs, which stay the reference. Each frame's numbers come from set::world through
// World::film_data; `param` is where a material's numbers start.

const TEX_WOOD: u32 = 1u;
const TEX_SCREEN: u32 = 3u;
const TEX_LEGEND: u32 = 4u;
const TEX_CURSOR: u32 = 5u;
const TEX_FACADE: u32 = 6u; // city::gpu
const TEX_SKY: u32 = 7u;
const TEX_SIGN: u32 = 8u;
const TEX_TITLE: u32 = 9u; // title::GPU_TITLE

const TAG_SCENE: i32 = 0; // cine::tag::SCENE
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

// ---------------------------------------------------------------- the city (city.rs)

/// city::hash3: three lattice coordinates to [0, 1).
fn hash3(x: i32, y: i32, z: i32) -> f32 {
    return hash1((bitcast<u32>(x) * 73856093u) ^ (bitcast<u32>(y) * 19349663u) ^ (bitcast<u32>(z) * 83492791u));
}

fn vnoise(p: vec3f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u3 = f * f * (vec3f(3.0) - 2.0 * f);
    let x = i32(i.x);
    let y = i32(i.y);
    let z = i32(i.z);
    let x00 = mix(hash3(x, y, z), hash3(x + 1, y, z), u3.x);
    let x10 = mix(hash3(x, y + 1, z), hash3(x + 1, y + 1, z), u3.x);
    let x01 = mix(hash3(x, y, z + 1), hash3(x + 1, y, z + 1), u3.x);
    let x11 = mix(hash3(x, y + 1, z + 1), hash3(x + 1, y + 1, z + 1), u3.x);
    return mix(mix(x00, x10, u3.y), mix(x01, x11, u3.y), u3.z);
}

fn fbm3(p: vec3f, octaves: u32) -> f32 {
    var v = 0.0;
    var a = 1.0;
    var fr = 1.0;
    var tot = 0.0;
    for (var o = 0u; o < octaves; o++) {
        v += vnoise(p * fr) * a;
        tot += a;
        a *= 0.5;
        fr *= 2.0;
    }
    return v / tot;
}

fn seg(x: f32, x0: f32, x1: f32, c0: vec3f, c1: vec3f) -> vec3f { return mix(c0, c1, (x - x0) / (x1 - x0)); }

// a facade: seed, lights out, room light
fn facade(b: u32, p: vec3f, n: vec3f, s: ptr<function, Surf>) {
    (*s).emit = vec3f(0.0);
    if n.z > 0.5 {
        let k = 0.02 + 0.03 * hash3(i32(floor(p.x * 3.0)), i32(floor(p.y * 3.0)), 7);
        (*s).albedo = vec3f(k);
        return;
    }
    let uu = select(p.x, p.y, abs(n.x) > 0.5);
    let cx = uu / 3.1;
    let cz = p.z / 3.2;
    let fx = cx - floor(cx);
    let fz = cz - floor(cz);
    let win = fx > 0.30 && fx < 0.70 && fz > 0.30 && fz < 0.80;
    if !win {
        let k = 0.07 + 0.05 * hash3(i32(floor(p.x * 0.7)), i32(floor(p.z * 0.7)), i32(floor(p.y * 0.7)));
        (*s).albedo = vec3f(k, k * 0.93, k * 0.85);
        return;
    }
    let rv = hash3(i32(floor(cx)), i32(floor(cz)), i32(film(b)));
    (*s).albedo = vec3f(0.01, 0.012, 0.016);
    if rv > 0.64 {
        let warmth = fract(rv * 7.13);
        var wcol: vec3f;
        if warmth <= 0.6 { wcol = seg(warmth, 0.0, 0.6, vec3f(1.0, 0.55, 0.25), vec3f(1.0, 0.72, 0.42)); }
        else if warmth <= 0.85 { wcol = seg(warmth, 0.6, 0.85, vec3f(1.0, 0.72, 0.42), vec3f(0.75, 0.85, 1.0)); }
        else { wcol = seg(warmth, 0.85, 1.0, vec3f(0.75, 0.85, 1.0), vec3f(0.55, 0.75, 1.0)); }
        let bright = fract(rv * 31.7) * 1.6 + 0.4;
        let edge = clamp(1.0 - abs(fx - 0.5) * 2.6, 0.0, 1.0);
        let cf = select(1.0, 1.0 - edge, fract(rv * 13.3) > 0.6);
        (*s).emit = wcol * bright * cf * 1.3 * (1.0 - 0.7 * film(b + 1u)) * film(b + 2u);
    }
}

// the sky: dawn, room light
fn sky(b: u32, dir: vec3f) -> vec3f {
    let e = clamp(2.0 * dir.z - 1.0, 0.0, 1.0);
    var night: vec3f;
    if e <= 0.12 { night = seg(e, 0.0, 0.12, vec3f(0.055, 0.035, 0.030), vec3f(0.030, 0.022, 0.028)); }
    else if e <= 0.5 { night = seg(e, 0.12, 0.5, vec3f(0.030, 0.022, 0.028), vec3f(0.004, 0.006, 0.014)); }
    else { night = vec3f(0.004, 0.006, 0.014); }
    var day: vec3f;
    if e <= 0.10 { day = seg(e, 0.0, 0.10, vec3f(0.55, 0.22, 0.10), vec3f(0.45, 0.25, 0.22)); }
    else if e <= 0.25 { day = seg(e, 0.10, 0.25, vec3f(0.45, 0.25, 0.22), vec3f(0.16, 0.16, 0.30)); }
    else if e <= 0.55 { day = seg(e, 0.25, 0.55, vec3f(0.16, 0.16, 0.30), vec3f(0.05, 0.09, 0.22)); }
    else { day = vec3f(0.05, 0.09, 0.22); }
    let c = mix(night, day, film(b));
    let nz = fbm3(dir * 3.0, 6u);
    let cl = 0.55 + (1.25 - 0.55) * clamp((nz - 0.35) / 0.4, 0.0, 1.0);
    return mix(c, c * cl, 0.6) * film(b + 1u);
}

// a neon sign: left x, baseline z, size, colour, length, characters
fn neon(b: u32, p: vec3f) -> vec3f {
    let adv = 0.6 * film(b + 2u);
    let ch_h = 2.0 * adv;
    let uu = (p.x - film(b)) / adv;
    let vv = (film(b + 1u) + 0.8 * ch_h - p.z) / ch_h;
    let i = floor(uu);
    if i < 0.0 || i >= film(b + 6u) || vv < 0.0 || vv >= 1.0 { return vec3f(0.0); }
    return fv3(b + 3u) * font_cov(u32(film(b + 7u + u32(i))), uu - i, vv);
}

// ---------------------------------------------------------------- the end title (title.rs)

// title.rs's layout: O.x, O.z, cell width, cols, rows, letter advance,
// left, baseline, the three lines' rows (b..b+10); the wordmark's left and
// top (b+11, b+12) and its 33 columns as pixel bits, r, g, b (b+13..144);
// the letters' glow (b+145..149); block, letters typed, the lines' alphas
// (b+150..154); then each line as length, amber from, amber to, characters
fn title_bold(ch: u32, uu: f32, vv: f32) -> f32 {
    let c = font_cov(ch, uu, vv);
    if uu >= 0.06 { return max(c, font_cov(ch, uu - 0.06, vv)); }
    return c;
}

const TG: u32 = 134u; // the wordmark's 2 + 33 * 4 numbers, before the rest

fn title(b: u32, p: vec3f, s: ptr<function, Surf>) {
    let cw = film(b + 2u);
    let cols = film(b + 3u);
    let colf = (p.x - film(b)) / cw + cols / 2.0;
    let rowf = (film(b + 1u) - p.z) / (2.0 * cw) + film(b + 4u) / 2.0;
    let a = film(b + 5u);
    let left = film(b + 6u);
    let base = film(b + 7u);
    (*s).albedo = vec3f(0.0);
    (*s).glyph = 0u;
    (*s).tag = TAG_SCENE;
    // the block cursor after the last letter typed
    let block = film(b + TG + 16u);
    let bx0 = left + film(b + TG + 17u) * a;
    if block > 0.0 && colf >= bx0 + 0.04 * a && colf < bx0 + 0.96 * a && abs(rowf - (base - 0.3 * a)) < 0.42 * a {
        (*s).emit = vec3f(0.80, 1.0, 0.92) * 0.5 * block;
        return;
    }
    var emit = vec3f(0.0);
    // Asciiverse's wordmark, a pixel to a column and half a row
    let lx = film(b + 11u);
    let ly = film(b + 12u);
    if film(b + TG + 20u) > 0.0 && rowf >= ly && rowf < ly + 2.0 && colf >= lx && colf < lx + 33.0 {
        let lb = b + 13u + u32(colf - lx) * 4u;
        let y = u32((rowf - ly) * 2.0);
        if ((u32(film(lb)) >> y) & 1u) == 1u {
            (*s).emit = fv3(lb + 1u) * film(b + TG + 20u);
        } else {
            (*s).emit = vec3f(0.0);
        }
        return;
    }
    // the title's letters, drawn large and bold: "blink"
    let uu = (colf - left) / a;
    let vv = (rowf - (base - 0.8 * a)) / a;
    if uu >= 0.0 && uu < 5.0 && vv >= 0.0 && vv < 1.0 {
        let i = u32(floor(uu));
        var word = array<u32, 5>(98u, 108u, 105u, 110u, 107u);
        emit += vec3f(0.95, 0.96, 1.0) * 0.5 * film(b + TG + 11u + i) * title_bold(word[i], uu - floor(uu), vv);
    }
    // the lines, a character to a cell
    var tb = b + TG + 21u;
    for (var line = 0u; line < 3u; line++) {
        let row = film(b + 8u + line);
        let alpha = film(b + TG + 18u + line);
        let len = film(tb);
        if alpha > 0.0 && rowf >= row && rowf < row + 1.0 {
            let start = floor((cols - len) / 2.0);
            let c = colf - start;
            if c >= 0.0 && c < len {
                let ch = u32(film(tb + 3u + u32(c)));
                if ch != 32u {
                    let cov = font_cov(ch, c - floor(c), rowf - row);
                    let amber = c >= film(tb + 1u) && c < film(tb + 2u);
                    let col = select(vec3f(0.35, 0.40, 0.55), vec3f(1.0, 0.70, 0.25) * 0.8, amber);
                    (*s).emit = emit + col * alpha * cov;
                    (*s).glyph = ch;
                    (*s).tag = select(TAG_SCREEN, TAG_TEXT, cov > 0.3);
                    return;
                }
            }
        }
        tb += 3u + u32(len);
    }
    (*s).emit = emit;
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
        case TEX_SCREEN: { screen(param, p, s); }
        case TEX_LEGEND: { legend(param, p, n, s); }
        case TEX_CURSOR: { (*s).albedo = vec3f(0.0); (*s).emit = cursor_ramp(n, v) * film(param); }
        case TEX_FACADE: { facade(param, p, n, s); }
        case TEX_SKY: { (*s).albedo = vec3f(0.0); (*s).emit = sky(param, -v); }
        case TEX_SIGN: { (*s).albedo = vec3f(0.0); (*s).emit = neon(param, p); }
        case TEX_TITLE: { title(param, p, s); }
        default: {}
    }
}
