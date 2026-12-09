// rig.rs - draws the fighters: 6 characters, 3 armours, 3 weapons. Everything is built from 3D primitives.
use crate::math::*;
use crate::mesh::*;
use crate::raster::*;

// pose channels (filled in by game.rs every frame)
pub const P_LEAN: usize = 0;    // body lean forward
pub const P_TWIST: usize = 1;   // torso twist
pub const P_NP: usize = 2;      // near arm (weapon arm): raise forward
pub const P_NR: usize = 3;      //   roll outward
pub const P_NE: usize = 4;      //   elbow bend
pub const P_OP: usize = 5;      // other arm
pub const P_OR: usize = 6;
pub const P_OE: usize = 7;
pub const P_LA: usize = 8;      // leg A hip
pub const P_LB: usize = 9;
pub const P_KA: usize = 10;     // knees
pub const P_KB: usize = 11;
pub const P_CROUCH: usize = 12;
pub const P_WR: usize = 13;     // wrist
pub const P_HEAD: usize = 14;   // head pitch
pub const P_FALL: usize = 15;   // fall over backwards
pub const P_SWAY: usize = 16;   // cape sway
pub static mut PO: [[f32; 20]; 2] = [[0.0; 20]; 2];
pub static mut HAND: [[f32; 6]; 2] = [[0.0; 6]; 2];   // world position + forearm direction of the weapon hand
pub static mut HIDE_W: [bool; 2] = [false; 2];        // weapon is flying / thrown
pub static mut CHAR_OF: [usize; 2] = [0, 3];
pub static mut WPN_OF: [usize; 2] = [0, 1];
pub static mut ARM_OF: [usize; 2] = [0, 0];
pub static mut ARMF: [f32; 2] = [1.0, 1.0];            // armour health 0..1
pub static mut FLASH_OF: [f32; 2] = [0.0; 2];
pub static mut CHARGE: [f32; 2] = [0.0; 2];            // weapon glows while charging
pub static mut HEADP: [[f32; 3]; 2] = [[0.0; 3]; 2];   // head world pos for the HUD

static SKIN: [[f32; 3]; 6] = [[0.93, 0.74, 0.58], [0.22, 0.60, 0.20], [0.75, 0.06, 0.08], [0.78, 0.10, 0.07], [0.52, 0.36, 0.70], [0.90, 0.80, 0.72]];
static S1: [[f32; 3]; 6] = [[0.08, 0.20, 0.62], [0.35, 0.18, 0.52], [0.75, 0.06, 0.08], [0.10, 0.10, 0.12], [0.20, 0.12, 0.38], [0.07, 0.38, 0.22]];
static S2: [[f32; 3]; 6] = [[0.72, 0.08, 0.10], [0.17, 0.50, 0.17], [0.07, 0.14, 0.55], [0.20, 0.20, 0.22], [0.85, 0.62, 0.14], [0.07, 0.07, 0.08]];
static TRIM: [[f32; 3]; 6] = [[0.92, 0.92, 0.95], [0.10, 0.10, 0.10], [0.06, 0.06, 0.08], [0.88, 0.68, 0.16], [0.88, 0.66, 0.15], [0.88, 0.68, 0.16]];
static BOOT: [[f32; 3]; 6] = [[0.55, 0.07, 0.08], [0.22, 0.60, 0.20], [0.07, 0.14, 0.55], [0.06, 0.06, 0.07], [0.30, 0.14, 0.12], [0.06, 0.06, 0.07]];
static SCALE: [f32; 6] = [1.0, 1.32, 0.95, 1.0, 1.40, 1.0];
static BULK: [f32; 6] = [1.0, 1.55, 0.82, 0.92, 1.45, 0.86];

// ---------- small drawing helpers ----------
fn ball(r: f32) { m_push(); m_scale(r, r, r); draw_mesh(M_SPHERE); m_pop(); }
fn ellip(x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32) { m_push(); m_translate(x, y, z); m_scale(rx, ry, rz); draw_mesh(M_SPHERE); m_pop(); }
fn blk(x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32) { m_push(); m_translate(x, y, z); m_scale(sx, sy, sz); draw_mesh(M_BOX); m_pop(); }
fn blk8(x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32) { m_push(); m_translate(x, y, z); m_scale(sx, sy, sz); draw_mesh(M_BOXY); m_pop(); }
fn limb(r: f32, len: f32) { m_push(); m_scale(r, len, r); draw_mesh(M_LIMB); m_pop(); }
fn cyl(x: f32, y: f32, z: f32, r: f32, h: f32) { m_push(); m_translate(x, y, z); m_scale(r, h, r); draw_mesh(M_CYL); m_pop(); }
fn cone(x: f32, y: f32, z: f32, r: f32, h: f32) { m_push(); m_translate(x, y, z); m_scale(r, h, r); draw_mesh(M_CONE); m_pop(); }
fn ring(x: f32, y: f32, z: f32, rx: f32, rz: f32) { m_push(); m_translate(x, y, z); m_scale(rx, rx, rz); draw_mesh(M_RING); m_pop(); }

fn skin(c: usize) { unsafe { mat(SKIN[c][0], SKIN[c][1], SKIN[c][2], 0.22, 3, 0.35); } }
fn s1(c: usize) { unsafe { mat(S1[c][0], S1[c][1], S1[c][2], 0.35, 3, 0.35); } }
fn s2(c: usize) { unsafe { mat(S2[c][0], S2[c][1], S2[c][2], 0.35, 3, 0.35); } }
fn trim(c: usize) { unsafe { mat(TRIM[c][0], TRIM[c][1], TRIM[c][2], 0.9, 5, 0.5); } }
fn boot(c: usize) { unsafe { mat(BOOT[c][0], BOOT[c][1], BOOT[c][2], 0.45, 3, 0.35); } }
fn rgb(r: f32, g: f32, b: f32, ks: f32) { mat(r, g, b, ks, 4, 0.45); }
fn gold() { mat(0.95, 0.72, 0.16, 1.1, 5, 0.6); }
fn steel() { mat(0.62, 0.65, 0.72, 1.1, 5, 0.6); }

// armour materials: type 0 nano suit, 1 vibranium weave, 2 hulkbuster; f = armour health
fn plate(a: usize, f: f32) {
    let d = 0.5 + 0.5 * f;
    if a == 0 { mat(0.15 * d, 0.17 * d, 0.22 * d, 1.0, 5, 0.6); }
    else if a == 1 { mat(0.17 * d, 0.09 * d, 0.27 * d, 0.9, 5, 0.6); }
    else { mat(0.78 * d, 0.07 * d, 0.07 * d, 1.0, 5, 0.5); }
}
fn glow(a: usize, f: f32) {
    let k = 0.25 + 0.75 * f;
    if a == 0 { emis(0.05 * k, 0.85 * k, 1.0 * k); }
    else if a == 1 { emis(0.60 * k, 0.22 * k, 1.0 * k); }
    else { emis(0.45 * k, 0.80 * k, 1.0 * k); }
}
fn gem(r: f32, g: f32, b: f32) { mat(r, g, b, 1.2, 5, 0.5); emis(r * 0.9, g * 0.9, b * 0.9); }

// ---------- weapons ----------
pub fn shield_model() {
    // axis = +Y (outward face is the top). radius 0.85
    unsafe { mat(0.75, 0.06, 0.08, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.85, 0.09);
    unsafe { mat(0.93, 0.93, 0.96, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.66, 0.115);
    unsafe { mat(0.75, 0.06, 0.08, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.48, 0.135);
    unsafe { mat(0.08, 0.18, 0.62, 1.2, 5, 0.6); }
    cyl(0.0, 0.0, 0.0, 0.33, 0.155);
    unsafe { mat(0.93, 0.93, 0.96, 1.2, 5, 0.6); }
    m_push(); m_translate(0.0, 0.16, 0.0); m_rotx(-1.5707963); m_scale(0.27, 0.27, 0.27); draw_mesh(M_STAR); m_pop();
    steel();
    m_push(); m_translate(0.0, 0.04, 0.0); m_scale(0.855, 0.855, 0.855); draw_mesh(M_RING); m_pop();
}
pub fn hammer_model() {
    // handle along Y, the head is at the bottom (y = -0.9 .. -1.5)
    unsafe { mat(0.28, 0.17, 0.09, 0.4, 3, 0.4); }
    cyl(0.0, -0.95, 0.0, 0.055, 1.25);
    steel();
    blk(0.0, -1.0, 0.0, 0.5, 0.27, 0.27);
    unsafe { mat(0.42, 0.45, 0.52, 1.0, 5, 0.5); }
    blk(0.0, -1.0, 0.0, 0.53, 0.2, 0.2);
    unsafe { mat(0.30, 0.18, 0.09, 0.5, 3, 0.4); }
    blk(0.0, -0.74, 0.0, 0.075, 0.06, 0.075);
    gold();
    cyl(0.0, -0.5, 0.0, 0.07, 0.05);
    ball(0.08);
}
fn gauntlet_hand(s: usize) {
    unsafe {
        let ch = CHARGE[s];
        gold();
        m_push(); m_translate(0.0, 0.12, 0.0); m_scale(0.20, 0.28, 0.20); draw_mesh(M_LIMB); m_pop();
        mat(0.75, 0.07, 0.07, 0.9, 5, 0.5);
        m_push(); m_translate(0.0, -0.02, 0.0); ellip(0.0, -0.05, 0.0, 0.17, 0.2, 0.17); m_pop();
        // palm repulsor
        mat(0.9, 0.95, 1.0, 1.0, 5, 0.5); emis(0.4 + ch, 0.8 + ch * 0.3, 1.0);
        m_push(); m_translate(0.0, -0.18, 0.12); ball(0.075 + 0.05 * ch); m_pop();
    }
}

// ---------- heads ----------
fn eyes(c: usize, glow_on: bool) {
    // two eyes on the front of the face (+Z)
    for_each_eye(c, glow_on);
}
fn for_each_eye(c: usize, glow_on: bool) {
    let mut k = 0;
    while k < 2 {
        let sx = if k == 0 { -1.0 } else { 1.0 };
        rgb(0.97, 0.97, 0.97, 0.9);
        if glow_on { emis(0.5, 0.9, 0.5); }
        ellip(sx * 0.105, 0.04, 0.255, 0.052, 0.04, 0.03);
        rgb(0.05, 0.08, 0.1, 0.9);
        ellip(sx * 0.105, 0.04, 0.282, 0.022, 0.025, 0.012);
        k += 1;
    }
    let _ = c;
}

fn head(c: usize, s: usize) {
    unsafe {
        let hs = if c == 1 { 0.92 } else if c == 4 { 0.98 } else { 1.0 };
        m_push(); m_scale(hs, hs, hs);
        let a = ARM_OF[s]; let f = ARMF[s];
        if c == 0 { // Captain America
            skin(c); ball(0.285);
            s1(0); ellip(0.0, 0.06, -0.055, 0.315, 0.30, 0.315);          // cowl
            s1(0); ellip(0.0, -0.02, -0.12, 0.3, 0.26, 0.28);
            rgb(0.95, 0.95, 0.97, 0.9); blk(0.0, 0.2, 0.262, 0.05, 0.035, 0.01);    // A mark
            m_push(); m_translate(-0.30, 0.13, 0.0); m_rotz(1.2); rgb(0.95, 0.95, 0.97, 0.9); cone(0.0, 0.0, 0.0, 0.05, 0.16); m_pop();
            m_push(); m_translate(0.30, 0.13, 0.0); m_rotz(-1.2); rgb(0.95, 0.95, 0.97, 0.9); cone(0.0, 0.0, 0.0, 0.05, 0.16); m_pop();
            eyes(c, false);
            rgb(0.5, 0.15, 0.15, 0.3); blk(0.0, -0.13, 0.245, 0.06, 0.012, 0.02);
        } else if c == 1 { // Hulk
            skin(c); ball(0.30);
            rgb(0.05, 0.05, 0.06, 0.5); ellip(0.0, 0.12, -0.07, 0.315, 0.27, 0.31);   // hair
            skin(c); s2(c); blk(0.0, 0.1, 0.225, 0.21, 0.05, 0.08);                  // brow
            skin(c); ellip(0.0, -0.15, 0.15, 0.21, 0.12, 0.15);                      // jaw
            rgb(0.88, 0.95, 0.85, 0.7); emis(0.25, 0.55, 0.2);
            ellip(-0.1, 0.05, 0.255, 0.05, 0.035, 0.03); ellip(0.1, 0.05, 0.255, 0.05, 0.035, 0.03);
            rgb(0.1, 0.25, 0.1, 0.2); blk(0.0, -0.12, 0.29, 0.1, 0.012, 0.02);
        } else if c == 2 { // Spider-Man
            s1(c); ball(0.30);
            rgb(0.04, 0.04, 0.05, 0.4);
            ring(0.0, 0.12, 0.0, 0.305, 0.305); ring(0.0, -0.05, 0.0, 0.30, 0.30);
            m_push(); m_rotx(1.5707963); ring(0.0, 0.0, 0.0, 0.302, 0.302); m_pop();
            // eye lenses
            let mut k = 0;
            while k < 2 {
                let sx = if k == 0 { -1.0 } else { 1.0 };
                m_push(); m_translate(sx * 0.125, 0.07, 0.25); m_rotz(-sx * 0.45);
                rgb(0.03, 0.03, 0.04, 0.3); ellip(0.0, 0.0, 0.0, 0.118, 0.078, 0.04);
                rgb(0.96, 0.97, 1.0, 1.0); emis(0.30, 0.30, 0.34); ellip(0.0, 0.0, 0.012, 0.100, 0.062, 0.035);
                m_pop();
                k += 1;
            }
        } else if c == 3 { // Red Skull
            skin(c); ball(0.29);
            rgb(0.02, 0.02, 0.03, 0.2);
            ellip(-0.105, 0.05, 0.245, 0.062, 0.075, 0.04); ellip(0.105, 0.05, 0.245, 0.062, 0.075, 0.04);
            ellip(0.0, -0.045, 0.28, 0.032, 0.048, 0.025);
            skin(c); mat(0.88, 0.16, 0.10, 0.2, 3, 0.3);
            ellip(-0.17, -0.03, 0.2, 0.06, 0.05, 0.05); ellip(0.17, -0.03, 0.2, 0.06, 0.05, 0.05);
            // teeth
            rgb(0.9, 0.88, 0.8, 0.5);
            let mut k = 0;
            while k < 6 { blk(-0.075 + 0.03 * (k as f32), -0.14, 0.255, 0.012, 0.03, 0.012); k += 1; }
            rgb(0.04, 0.04, 0.05, 0.3); blk(0.0, -0.115, 0.262, 0.1, 0.01, 0.01);
            // peaked cap
            s1(c); cyl(0.0, 0.17, 0.0, 0.31, 0.14);
            rgb(0.03, 0.03, 0.04, 0.5); m_push(); m_translate(0.0, 0.17, 0.12); m_scale(0.31, 0.03, 0.24); draw_mesh(M_CYL); m_pop();
            gold(); ball(0.04); m_push(); m_translate(0.0, 0.24, 0.31); ball(0.045); m_pop();
        } else if c == 4 { // Thanos
            skin(c); ball(0.30);
            skin(c); ellip(0.0, -0.2, 0.1, 0.2, 0.14, 0.17);                    // big chin
            gold(); ellip(0.0, 0.1, -0.07, 0.325, 0.28, 0.32);                // helmet
            gold(); blk8(0.0, 0.36, -0.02, 0.05, 0.1, 0.34);                  // crest
            rgb(0.18, 0.1, 0.3, 0.2); blk(-0.1, 0.095, 0.26, 0.085, 0.015, 0.02); blk(0.1, 0.095, 0.26, 0.085, 0.015, 0.02);
            rgb(1.0, 0.85, 0.3, 0.8); emis(0.6, 0.4, 0.05); ellip(-0.1, 0.04, 0.265, 0.04, 0.028, 0.02); ellip(0.1, 0.04, 0.265, 0.04, 0.028, 0.02);
            rgb(0.12, 0.06, 0.2, 0.2); blk(0.0, -0.1, 0.27, 0.11, 0.012, 0.02);
        } else { // Loki
            skin(c); ball(0.285);
            rgb(0.04, 0.04, 0.05, 0.6); ellip(0.0, 0.07, -0.08, 0.305, 0.29, 0.30);     // hair
            m_push(); m_translate(0.0, -0.1, -0.22); m_scale(0.2, 0.6, 0.14); draw_mesh(M_LIMB); m_pop();
            eyes(c, true);
            gold(); ring(0.0, 0.2, -0.02, 0.3, 0.3);
            gold(); blk(0.0, 0.215, 0.285, 0.035, 0.05, 0.02);
            // horns
            let mut k = 0;
            while k < 2 {
                let sx = if k == 0 { -1.0 } else { 1.0 };
                m_push(); m_translate(sx * 0.22, 0.24, -0.02); m_rotz(-sx * 0.55); gold(); cone(0.0, 0.0, 0.0, 0.075, 0.42);
                m_translate(0.0, 0.38, 0.0); m_rotz(sx * 0.75); cone(0.0, 0.0, 0.0, 0.05, 0.3); m_pop();
                k += 1;
            }
            rgb(0.5, 0.2, 0.2, 0.3); blk(0.015, -0.12, 0.25, 0.05, 0.01, 0.02);
        }
        // armour helmets
        if a == 1 { gold(); ring(0.0, 0.16, 0.0, 0.33, 0.33); gem(0.6, 0.2, 1.0); m_push(); m_translate(0.0, 0.16, 0.34); ball(0.03); m_pop(); }
        if a == 2 {
            plate(2, f); ellip(0.0, 0.1, -0.09, 0.345, 0.3, 0.33);
            gold(); ring(0.0, 0.2, 0.0, 0.34, 0.34);
            gold(); blk8(0.0, 0.4, -0.04, 0.04, 0.09, 0.28);
        }
        if a == 0 { glow(0, f); rgb(0.1, 0.1, 0.12, 0.9); ring(0.0, -0.27, 0.0, 0.26, 0.26); }
        m_pop();
    }
}

// ---------- arms ----------
// side: +1 = character's left (+X), -1 = right. near = this is the weapon arm
fn arm(s: usize, side: f32, pitch: f32, roll: f32, elbow: f32, near: bool) {
    unsafe {
        let c = CHAR_OF[s]; let bk = BULK[c] * (if ARM_OF[s] == 2 { 1.12 } else { 1.0 });
        let a = ARM_OF[s]; let f = ARMF[s];
        let hide = near && HIDE_W[s];
        m_push();
        m_translate(side * (0.52 * bk + 0.07), 1.02, 0.0);
        // shoulder joint + pauldron
        if c == 4 { gold(); ellip(side * 0.02, 0.06, 0.0, 0.29 * bk, 0.19, 0.27 * bk); }
        else if c == 5 { gold(); ellip(side * 0.02, 0.04, 0.0, 0.21 * bk, 0.11, 0.2 * bk); }
        else if c == 3 { gold(); blk(side * 0.03, 0.12, 0.0, 0.17, 0.03, 0.14); }
        if c == 1 { skin(c); } else if c == 0 { s1(0); } else { s1(c); }
        ball(0.17 * bk);
        if a == 0 { plate(0, f); ellip(side * 0.04, 0.05, 0.0, 0.2 * bk, 0.12, 0.19 * bk); glow(0, f); ring(side * 0.04, 0.0, 0.0, 0.2 * bk, 0.19 * bk); }
        if a == 1 { plate(1, f); ellip(side * 0.06, 0.07, 0.0, 0.25 * bk, 0.17, 0.24 * bk); gold(); ring(side * 0.06, 0.0, 0.0, 0.25 * bk, 0.24 * bk); }
        if a == 2 { plate(2, f); ellip(side * 0.1, 0.1, 0.0, 0.34 * bk, 0.24, 0.32 * bk); gold(); ring(side * 0.1, 0.0, 0.0, 0.34 * bk, 0.32 * bk); glow(2, f); ball(0.0); }
        m_rotz(side * roll);
        m_rotx(-pitch);
        // upper arm
        if c == 1 || c == 4 { skin(c); } else if c == 0 { s1(0); } else if c == 5 { s1(5); } else { s1(c); }
        limb(0.135 * bk, 0.6);
        if c == 2 { s2(2); cyl(0.0, -0.5, 0.0, 0.0, 0.0); }
        if a == 1 { plate(1, f); m_push(); m_translate(0.0, -0.1, 0.0); m_scale(0.18 * bk, 0.3, 0.18 * bk); draw_mesh(M_LIMB); m_pop(); }
        if a == 2 { plate(2, f); m_push(); m_translate(0.0, -0.05, 0.0); m_scale(0.2 * bk, 0.4, 0.2 * bk); draw_mesh(M_LIMB); m_pop(); }
        m_translate(0.0, -0.6, 0.0);
        if c == 1 || c == 4 { skin(c); } else if c == 0 { s1(0); } else { s1(c); }
        ball(0.12 * bk);
        m_rotx(-elbow);
        // forearm
        if c == 1 || c == 4 || c == 3 && false { skin(c); } else if c == 3 { s1(3); } else if c == 0 { s2(0); } else if c == 2 { s2(2); } else if c == 5 { s2(5); } else { s1(c); }
        if c == 4 { skin(c); }
        limb(0.115 * bk, 0.56);
        if c == 0 { s2(0); cyl(0.0, -0.56, 0.0, 0.0, 0.0); m_push(); m_translate(0.0, -0.18, 0.0); m_scale(0.15 * bk, 0.2, 0.15 * bk); draw_mesh(M_LIMB); m_pop(); }
        if c == 4 { gold(); m_push(); m_translate(0.0, -0.05, 0.0); m_scale(0.16 * bk, 0.34, 0.16 * bk); draw_mesh(M_LIMB); m_pop(); }
        if c == 5 { gold(); m_push(); m_translate(0.0, -0.1, 0.0); m_scale(0.135, 0.3, 0.135); draw_mesh(M_LIMB); m_pop(); }
        if a == 0 { plate(0, f); m_push(); m_translate(0.0, -0.08, 0.0); m_scale(0.15 * bk, 0.34, 0.15 * bk); draw_mesh(M_LIMB); m_pop(); glow(0, f); ring(0.0, -0.3, 0.0, 0.15 * bk, 0.15 * bk); }
        if a == 1 { plate(1, f); m_push(); m_translate(0.0, -0.05, 0.0); m_scale(0.17 * bk, 0.42, 0.17 * bk); draw_mesh(M_LIMB); m_pop(); gold(); ring(0.0, -0.45, 0.0, 0.17 * bk, 0.17 * bk); }
        if a == 2 { plate(2, f); m_push(); m_translate(0.0, -0.02, 0.0); m_scale(0.23 * bk, 0.5, 0.23 * bk); draw_mesh(M_LIMB); m_pop(); gold(); ring(0.0, -0.4, 0.0, 0.23 * bk, 0.23 * bk); ring(0.0, -0.1, 0.0, 0.2 * bk, 0.2 * bk); }
        m_translate(0.0, -0.58, 0.0);
        // hand
        if c == 0 { s2(0); } else if c == 2 { s2(2); } else if c == 3 || c == 5 { s1(c); } else { skin(c); }
        if c == 3 { rgb(0.05, 0.05, 0.06, 0.4); }
        let hr = 0.12 * bk * (if a == 2 { 1.45 } else { 1.0 });
        if a == 2 { plate(2, f); }
        ball(hr);
        if near {
            // remember where the weapon hand is (used for projectiles / muzzle flashes)
            HAND[s][0] = MS[SP][3]; HAND[s][1] = MS[SP][7]; HAND[s][2] = MS[SP][11];
            HAND[s][3] = -MS[SP][1]; HAND[s][4] = -MS[SP][5]; HAND[s][5] = -MS[SP][9];
        }
        if near && !hide {
            let w = WPN_OF[s];
            m_push();
            m_rotx(-PO[s][P_WR]);
            if w == 0 {
                // shield strapped to the forearm, face turned outward
                m_translate(side * 0.2, 0.55, 0.0);
                m_rotz(-side * 1.5707963);
                m_scale(0.62, 0.62, 0.62);
                shield_model();
            } else if w == 1 {
                gauntlet_hand(s);
            } else {
                m_rotx(-0.9);
                hammer_model();
                let ch = CHARGE[s];
                if ch > 0.01 { rgb(0.7, 0.85, 1.0, 0.5); emis(0.4 * ch, 0.6 * ch, 1.0 * ch); m_push(); m_translate(0.0, -1.0, 0.0); ball(0.2 * ch); m_pop(); }
            }
            m_pop();
        }
        if !near && c == 4 {
            // the Infinity Gauntlet on Thanos' free hand
            gold(); m_push(); m_translate(0.0, 0.02, 0.0); ellip(0.0, -0.04, 0.0, 0.2, 0.24, 0.2); m_pop();
            gem(1.0, 0.1, 0.1); m_push(); m_translate(-0.1, -0.08, 0.14); ball(0.045); m_pop();
            gem(1.0, 0.5, 0.05); m_push(); m_translate(0.0, -0.06, 0.18); ball(0.045); m_pop();
            gem(1.0, 0.95, 0.1); m_push(); m_translate(0.1, -0.08, 0.14); ball(0.045); m_pop();
            gem(0.2, 1.0, 0.3); m_push(); m_translate(-0.06, -0.17, 0.15); ball(0.045); m_pop();
            gem(0.2, 0.5, 1.0); m_push(); m_translate(0.06, -0.17, 0.15); ball(0.045); m_pop();
            gem(0.7, 0.2, 1.0); m_push(); m_translate(0.0, -0.22, 0.12); ball(0.045); m_pop();
        }
        m_pop();
    }
}

// ---------- legs ----------
fn leg(s: usize, side: f32, hip: f32, knee: f32) {
    unsafe {
        let c = CHAR_OF[s]; let bk = BULK[c] * (if ARM_OF[s] == 2 { 1.12 } else { 1.0 });
        let a = ARM_OF[s]; let f = ARMF[s];
        m_push();
        m_translate(side * 0.2 * bk, 0.0, 0.0);
        m_rotx(-hip);
        // thigh
        if c == 1 { mat(0.35, 0.18, 0.52, 0.3, 3, 0.35); } else if c == 0 { s1(0); } else if c == 2 { s1(2); } else if c == 3 { s1(3); } else if c == 4 { s1(4); } else { s1(5); }
        if c == 4 { rgb(0.2, 0.12, 0.38, 0.3); }
        limb(0.18 * bk, 0.8);
        if a == 1 { plate(1, f); m_push(); m_translate(0.0, -0.05, 0.0); m_scale(0.21 * bk, 0.5, 0.21 * bk); draw_mesh(M_LIMB); m_pop(); }
        if a == 2 { plate(2, f); m_push(); m_translate(0.0, -0.03, 0.0); m_scale(0.26 * bk, 0.6, 0.26 * bk); draw_mesh(M_LIMB); m_pop(); }
        if a == 0 { glow(0, f); m_push(); m_translate(0.0, -0.1, 0.17 * bk); m_scale(0.012, 0.5, 0.012); draw_mesh(M_BOX); m_pop(); }
        m_translate(0.0, -0.8, 0.0);
        if c == 1 { skin(1); } else if c == 0 { s1(0); } else if c == 2 { s1(2); } else if c == 3 { s1(3); } else if c == 4 { s1(4); } else { s1(5); }
        ball(0.155 * bk);
        if a == 2 { gold(); ball(0.2 * bk); }
        m_rotx(knee);
        // shin + boot
        if c == 1 { skin(1); } else if c == 0 { s1(0); } else if c == 2 { s2(2); } else { boot(c); }
        limb(0.14 * bk, 0.78);
        if a == 0 { plate(0, f); m_push(); m_translate(0.0, -0.12, 0.05); m_scale(0.15 * bk, 0.46, 0.15 * bk); draw_mesh(M_LIMB); m_pop(); glow(0, f); ring(0.0, -0.5, 0.0, 0.15 * bk, 0.15 * bk); }
        if a == 1 { plate(1, f); m_push(); m_translate(0.0, -0.08, 0.03); m_scale(0.18 * bk, 0.55, 0.18 * bk); draw_mesh(M_LIMB); m_pop(); gold(); ring(0.0, -0.6, 0.0, 0.18 * bk, 0.18 * bk); }
        if a == 2 { plate(2, f); m_push(); m_translate(0.0, -0.05, 0.03); m_scale(0.24 * bk, 0.7, 0.24 * bk); draw_mesh(M_LIMB); m_pop(); gold(); ring(0.0, -0.3, 0.0, 0.24 * bk, 0.24 * bk); }
        m_translate(0.0, -0.78, 0.0);
        boot(c);
        if a == 2 { plate(2, f); }
        ball(0.13 * bk);
        blk(0.0, -0.075, 0.13 * bk, 0.14 * bk, 0.08, 0.26 * bk);
        m_pop();
    }
}

// ---------- the whole fighter ----------
pub fn draw_fighter(s: usize, x: f32, y: f32, z: f32, yaw: f32, near_side: f32) {
    unsafe {
        let c = CHAR_OF[s]; let a = ARM_OF[s]; let f = ARMF[s];
        let sc = SCALE[c]; let bk = BULK[c] * (if a == 2 { 1.12 } else { 1.0 });
        MFLASH = FLASH_OF[s] * 0.5;
        m_push();
        m_translate(x, y, z);
        m_roty(yaw);
        let fall = PO[s][P_FALL];
        if fall > 0.0 { m_translate(0.0, 0.35 * sc * smooth(fall / 1.5), 0.0); m_rotx(-fall); }
        m_scale(sc, sc, sc);
        m_translate(0.0, 1.62 - PO[s][P_CROUCH], 0.0);
        // legs (not affected by lean)
        leg(s, -1.0, PO[s][P_LA], PO[s][P_KA]);
        leg(s, 1.0, PO[s][P_LB], PO[s][P_KB]);
        // pelvis / belt
        if c == 1 { mat(0.35, 0.18, 0.52, 0.3, 3, 0.35); } else if c == 0 { s1(0); } else if c == 2 { s1(2); } else if c == 3 { s1(3); } else if c == 4 { s1(4); } else { s1(5); }
        blk(0.0, -0.02, 0.0, 0.31 * bk, 0.17, 0.21 * bk);
        if c == 3 {
            s1(3); m_push(); m_translate(0.0, 0.1, 0.0); m_scale(0.42 * bk, 0.95, 0.3 * bk); draw_mesh(M_LIMB); m_pop();   // coat skirt
        }
        if c == 4 { s1(4); m_push(); m_translate(0.0, 0.1, 0.12); m_scale(0.3, 0.8, 0.05); draw_mesh(M_LIMB); m_pop(); }
        if c == 0 { rgb(0.45, 0.3, 0.12, 0.4); blk(0.0, 0.14, 0.0, 0.325 * bk, 0.07, 0.215 * bk); trim(0); blk(0.0, 0.14, 0.22 * bk, 0.05, 0.045, 0.01); }
        if c == 5 || c == 3 || c == 4 { gold(); blk(0.0, 0.14, 0.0, 0.325 * bk, 0.06, 0.215 * bk); }
        if c == 2 { s2(2); blk(0.0, 0.14, 0.0, 0.325 * bk, 0.07, 0.215 * bk); }
        // upper body
        m_push();
        m_rotx(PO[s][P_LEAN]);
        m_roty(PO[s][P_TWIST]);
        // abdomen
        if c == 1 || c == 4 && false { skin(c); } else if c == 0 { s1(0); } else if c == 2 { s1(2); } else if c == 3 { s1(3); } else if c == 4 { s1(4); } else if c == 5 { s1(5); }
        if c == 1 { skin(1); }
        blk(0.0, 0.34, 0.0, 0.31 * bk, 0.3, 0.2 * bk);
        if c == 0 {   // stripes
            let mut k = 0;
            while k < 5 { if k % 2 == 0 { rgb(0.75, 0.07, 0.09, 0.4); } else { rgb(0.93, 0.93, 0.95, 0.4); } blk(0.0, 0.2 + 0.11 * (k as f32), 0.0, 0.318 * bk, 0.052, 0.208 * bk); k += 1; }
        }
        if c == 1 { skin(1); let mut k = 0; while k < 3 { ellip(-0.1, 0.5 - 0.14 * (k as f32), 0.17, 0.085, 0.06, 0.05); ellip(0.1, 0.5 - 0.14 * (k as f32), 0.17, 0.085, 0.06, 0.05); k += 1; } }
        // chest
        if c == 1 { skin(1); } else if c == 0 { s1(0); } else if c == 2 { s1(2); } else if c == 3 { s1(3); } else if c == 4 { gold(); } else { s1(5); }
        blk(0.0, 0.85, 0.0, 0.45 * bk, 0.42, 0.27 * bk);
        if c == 0 { trim(0); m_push(); m_translate(0.0, 0.88, 0.285 * bk); m_scale(0.2, 0.2, 0.2); draw_mesh(M_STAR); m_pop(); }
        if c == 1 { skin(1); ellip(-0.2, 0.93, 0.2, 0.19, 0.15, 0.12); ellip(0.2, 0.93, 0.2, 0.19, 0.15, 0.12); }
        if c == 2 {
            s2(2); blk(-0.43 * bk, 0.8, 0.0, 0.05, 0.4, 0.26 * bk); blk(0.43 * bk, 0.8, 0.0, 0.05, 0.4, 0.26 * bk);
            rgb(0.04, 0.04, 0.05, 0.4);
            ring(0.0, 0.66, 0.0, 0.452 * bk, 0.272 * bk); ring(0.0, 0.84, 0.0, 0.455 * bk, 0.275 * bk); ring(0.0, 1.0, 0.0, 0.45 * bk, 0.27 * bk);
            ellip(0.0, 0.84, 0.275 * bk, 0.05, 0.06, 0.03);    // spider body
            m_push(); m_translate(0.0, 0.84, 0.28 * bk);
            let mut k = 0;
            while k < 4 {
                let ang = 0.45 + 0.4 * (k as f32);
                m_push(); m_rotz(ang + 0.2); m_translate(0.0, 0.1, 0.0); m_scale(0.012, 0.2, 0.012); draw_mesh(M_CYL); m_pop();
                m_push(); m_rotz(-ang - 0.2); m_translate(0.0, 0.1, 0.0); m_scale(0.012, 0.2, 0.012); draw_mesh(M_CYL); m_pop();
                k += 1;
            }
            m_pop();
        }
        if c == 3 {
            gold(); ellip(-0.12, 1.0, 0.27 * bk, 0.025, 0.025, 0.02); ellip(-0.12, 0.8, 0.27 * bk, 0.025, 0.025, 0.02); ellip(-0.12, 0.6, 0.27 * bk, 0.025, 0.025, 0.02);
            gold(); m_push(); m_translate(0.0, 1.0, 0.0); m_rotz(0.55); blk(0.0, 0.0, 0.265 * bk, 0.03, 0.55, 0.012); m_pop();
        }
        if c == 4 { s1(4); blk(0.0, 0.5, 0.0, 0.28, 0.3, 0.19 * bk); gold(); blk(0.0, 1.0, 0.27 * bk, 0.18, 0.14, 0.02); rgb(0.35, 0.1, 0.6, 0.6); emis(0.15, 0.04, 0.3); ball(0.0); }
        if c == 5 {
            rgb(0.04, 0.04, 0.05, 0.5);
            m_push(); m_rotz(0.65); blk(0.0, 0.0, 0.27 * bk, 0.03, 0.52, 0.015); m_pop();
            m_push(); m_translate(0.0, 0.85, 0.0); m_rotz(-0.65); blk(0.0, 0.0, 0.27 * bk, 0.03, 0.52, 0.015); m_pop();
            gold(); blk(0.0, 0.85, 0.275 * bk, 0.07, 0.07, 0.015);
            // cape
            mat(0.06, 0.42, 0.24, 0.3, 3, 0.4);
            m_push(); m_translate(0.0, 0.7, -0.3 * bk); m_rotx(0.1 + PO[s][P_SWAY]); m_translate(0.0, -0.55, 0.0); m_scale(0.5 * bk, 0.95, 0.045); draw_mesh(M_BOX); m_pop();
        }
        if c == 3 { s1(3); m_push(); m_translate(0.0, 0.7, -0.27 * bk); m_rotx(0.08 + PO[s][P_SWAY]); m_translate(0.0, -0.5, 0.0); m_scale(0.42 * bk, 0.85, 0.05); draw_mesh(M_BOX); m_pop(); }
        // armour on torso
        if a == 0 {
            plate(0, f); blk8(0.0, 0.88, 0.075 * bk, 0.37 * bk, 0.3, 0.26 * bk);
            blk8(0.0, 0.4, 0.04, 0.28 * bk, 0.26, 0.2 * bk);
            glow(0, f); m_push(); m_translate(0.0, 0.86, 0.3 * bk); m_rotx(1.5707963); m_scale(0.12, 0.12, 0.12); draw_mesh(M_TORUS); m_pop();
            rgb(0.5, 0.95, 1.0, 0.9); emis(0.4 * (0.25 + 0.75 * f), 0.9 * (0.25 + 0.75 * f), 1.0 * (0.25 + 0.75 * f)); ellip(0.0, 0.86, 0.29 * bk, 0.07, 0.07, 0.04);
            glow(0, f); rgb(0.1, 0.1, 0.12, 0.5); glow(0, f);
            blk(-0.2, 0.55, 0.255 * bk, 0.012, 0.3, 0.012); blk(0.2, 0.55, 0.255 * bk, 0.012, 0.3, 0.012);
            blk(-0.26, 1.0, 0.25 * bk, 0.02, 0.12, 0.012); blk(0.26, 1.0, 0.25 * bk, 0.02, 0.12, 0.012);
        } else if a == 1 {
            plate(1, f); blk8(0.0, 0.88, 0.04 * bk, 0.47 * bk, 0.4, 0.3 * bk);
            blk8(0.0, 0.58, 0.04, 0.4 * bk, 0.1, 0.22 * bk); blk8(0.0, 0.38, 0.04, 0.38 * bk, 0.1, 0.22 * bk); blk8(0.0, 0.2, 0.04, 0.36 * bk, 0.09, 0.22 * bk);
            let mut k = 0;
            while k < 5 {
                let hx = -0.3 + 0.15 * (k as f32);
                gold(); m_push(); m_translate(hx * bk, 0.95 + 0.1 * (if k % 2 == 0 { 0.0 } else { -1.0 }), 0.31 * bk); m_rotx(1.5707963); m_scale(0.075, 0.025, 0.075); draw_mesh(M_HEX); m_pop();
                k += 1;
            }
            glow(1, f); gem(0.65, 0.25, 1.0); m_push(); m_translate(0.0, 0.8, 0.33 * bk); ball(0.055); m_pop();
        } else if a == 2 {
            plate(2, f); blk8(0.0, 0.88, 0.05 * bk, 0.6 * bk, 0.5, 0.39 * bk);
            blk8(0.0, 0.34, 0.04, 0.42 * bk, 0.32, 0.27 * bk);
            gold(); blk8(0.0, 0.88, 0.05 * bk, 0.34 * bk, 0.52, 0.4 * bk);
            plate(2, f); blk8(0.0, 0.88, 0.07 * bk, 0.32 * bk, 0.5, 0.405 * bk);
            gold(); blk(0.0, 0.5, 0.4 * bk, 0.4 * bk, 0.03, 0.02);
            rgb(0.55, 0.9, 1.0, 1.0); glow(2, f); m_push(); m_translate(0.0, 0.92, 0.45 * bk); m_rotx(1.5707963); m_scale(0.13, 0.13, 0.13); draw_mesh(M_TORUS); m_pop();
            rgb(0.8, 0.95, 1.0, 1.0); emis(0.5 * (0.25 + 0.75 * f), 0.85 * (0.25 + 0.75 * f), 1.0 * (0.25 + 0.75 * f)); ellip(0.0, 0.92, 0.44 * bk, 0.09, 0.09, 0.05);
            // thruster pack
            plate(2, f); blk8(-0.22 * bk, 0.9, -0.42 * bk, 0.17, 0.3, 0.13); blk8(0.22 * bk, 0.9, -0.42 * bk, 0.17, 0.3, 0.13);
            rgb(0.5, 0.85, 1.0, 0.9); emis(0.3, 0.7, 1.0); ellip(-0.22 * bk, 0.62, -0.42 * bk, 0.09, 0.05, 0.09); ellip(0.22 * bk, 0.62, -0.42 * bk, 0.09, 0.05, 0.09);
        }
        // neck + head
        if c == 3 { s1(3); } else { skin(c); }
        if c == 2 { s1(2); }
        if c == 0 || c == 5 { skin(c); }
        cyl(0.0, 1.22, 0.0, 0.12 * bk, 0.14);
        m_push(); m_translate(0.0, 1.55, 0.02); m_rotx(PO[s][P_HEAD]);
        head(c, s);
        // head world position for the HUD
        HEADP[s][0] = MS[SP][3]; HEADP[s][1] = MS[SP][7] + 0.45 * sc; HEADP[s][2] = MS[SP][11];
        m_pop();
        // arms: near = the one facing the camera
        let (pn, rn, en) = (PO[s][P_NP], PO[s][P_NR], PO[s][P_NE]);
        let (po, ro, eo) = (PO[s][P_OP], PO[s][P_OR], PO[s][P_OE]);
        arm(s, near_side, pn, rn, en, true);
        arm(s, -near_side, po, ro, eo, false);
        m_pop();
        m_pop();
    }
}

// the glowing arena floor
pub fn draw_stage(radius: f32, r: f32, g: f32, b: f32) {
    unsafe {

        mat(0.05, 0.05, 0.07, 0.6, 4, 0.5); emis(r * 0.9, g * 0.9, b * 0.9);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.985, 0.35, radius * 0.985); draw_mesh(M_WIRE); m_pop();
        emis(r * 0.45, g * 0.45, b * 0.45);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.66, 0.35, radius * 0.66); draw_mesh(M_WIRE); m_pop();
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 0.33, 0.35, radius * 0.33); draw_mesh(M_WIRE); m_pop();
        emis(r * 0.5, g * 0.5, b * 0.5);
        m_push(); m_translate(0.0, 0.01, 0.0); m_scale(radius * 1.0, 0.7, radius * 1.0); draw_mesh(M_WIRE); m_pop();
        mat(0.0, 0.0, 0.0, 0.0, 1, 0.0);
    }
}
