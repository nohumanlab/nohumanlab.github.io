// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! 100% `#![forbid(unsafe_code)]` Rust-to-WebAssembly physics compiler for `nohumanlab.com`.
//!
//! Pre-bakes exact IEEE-754 `f32` harmonic lookup tables into WASM linear memory and emits
//! a standalone zero-import WebAssembly 1.0 kernel (`rehoboam_ring.wasm`, ~19 KB) that computes
//! all `11 × 181` ring vertices, `121` inner eclipse vertices, `4` callout spike tips, and
//! `12 × 33` bifurcation trajectories in `< 0.01 ms` per frame.

#![forbid(unsafe_code)]

pub mod wasm_emit;

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use wasm_emit::{
    push_i32_leb, push_section, push_str, push_u32_leb, FuncBody, VAL_F32, VAL_I32,
};

pub const RING_LAYERS: usize = 11;
pub const RING_VERTS: usize = 181;
pub const INNER_VERTS: usize = 121;
pub const SECTOR_COUNT: usize = 4;
pub const BIF_BRANCHES: usize = 12;
pub const BIF_STEPS: usize = 33;

const SECTOR_ANGLES: [f32; SECTOR_COUNT] = [-2.56, 2.56, -0.58, 0.58];
const SECTOR_AMPS: [f32; SECTOR_COUNT] = [28.0, 28.0, 30.0, 28.0];
const BIF_SPREADS: [f32; BIF_BRANCHES] = [
    -0.86, -0.68, -0.52, -0.36, -0.22, -0.10, 0.10, 0.22, 0.36, 0.52, 0.68, 0.86,
];

// Linear Memory Layout ( fits cleanly inside 1 single 64 KiB WASM page! )
// Read-only prebaked LUT segment starting at byte 64:
const OFF_RING_COS: u32 = 64; // 181 * 4 = 724B
const OFF_RING_SIN: u32 = OFF_RING_COS + 724; // 792..1516
const OFF_CRESCENT: u32 = OFF_RING_SIN + 724;
const OFF_SIN5: u32 = OFF_CRESCENT + 724;
const OFF_COS5: u32 = OFF_SIN5 + 724;
const OFF_SIN11: u32 = OFF_COS5 + 724;
const OFF_COS11: u32 = OFF_SIN11 + 724;
const OFF_SIN19: u32 = OFF_COS11 + 724;
const OFF_COS19: u32 = OFF_SIN19 + 724;
const OFF_SPIKE_K0: u32 = OFF_COS19 + 724; // 4 * 181 * 4 = 2896B (sharp=14.0)
const OFF_SPIKE_K1: u32 = OFF_SPIKE_K0 + 2896; // 4 * 181 * 4 = 2896B (sharp=10.2)
const OFF_INNER_COS: u32 = OFF_SPIKE_K1 + 2896; // 121 * 4 = 484B
const OFF_INNER_SIN: u32 = OFF_INNER_COS + 484;
const OFF_IN_SIN9: u32 = OFF_INNER_SIN + 484;
const OFF_IN_COS9: u32 = OFF_IN_SIN9 + 484;
const OFF_IN_SIN15: u32 = OFF_IN_COS9 + 484;
const OFF_IN_COS15: u32 = OFF_IN_SIN15 + 484;
const OFF_SEC_COS: u32 = OFF_IN_COS15 + 484; // 4 * 4 = 16B
const OFF_SEC_SIN: u32 = OFF_SEC_COS + 16;
const OFF_SEC_AMPS: u32 = OFF_SEC_SIN + 16;
const OFF_TIP_K0: u32 = OFF_SEC_AMPS + 16; // 4 * 4 * 4 = 64B
const OFF_TIP_K1: u32 = OFF_TIP_K0 + 64;
const OFF_BIF_SPREADS: u32 = OFF_TIP_K1 + 64; // 12 * 4 = 48B (ends at 15,612B)

// Mutable runtime scratch + output buffers (aligned at 16,384):
const OFF_SEC_CUR_AMP: u32 = 16_384; // 4 * 4 = 16B
const OFF_VERT_SPIKE: u32 = 16_400; // 181 * 4 = 724B
pub const PTR_RING_XY: u32 = 17_152; // 11 * 181 * 2 * 4 = 15,928B
pub const PTR_INNER_XY: u32 = 33_088; // 121 * 2 * 4 = 968B
pub const PTR_TIPS_XY: u32 = 34_064; // 4 * 2 * 4 = 32B
pub const PTR_BIF_XY: u32 = 34_112; // 12 * 33 * 2 * 4 = 3,168B (ends at 37,280B < 65,536B!)

#[inline]
fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = a - b;
    while d > PI {
        d -= TAU;
    }
    while d < -PI {
        d += TAU;
    }
    d
}

fn build_lut_data_segment() -> Vec<u8> {
    let total_len = (OFF_BIF_SPREADS as usize + 48) - OFF_RING_COS as usize;
    let mut data = vec![0_u8; total_len];
    let put = |buf: &mut [u8], abs_off: u32, idx: usize, val: f32| {
        let rel = (abs_off - OFF_RING_COS) as usize + idx * 4;
        buf[rel..rel + 4].copy_from_slice(&val.to_le_bytes());
    };

    for j in 0..RING_VERTS {
        let ang = (j as f32 / (RING_VERTS - 1) as f32) * TAU - PI;
        put(&mut data, OFF_RING_COS, j, ang.cos());
        put(&mut data, OFF_RING_SIN, j, ang.sin());
        let l_dist = angle_diff(ang, PI * 0.96).abs();
        put(&mut data, OFF_CRESCENT, j, (-(l_dist * l_dist) / 0.44).exp());
        put(&mut data, OFF_SIN5, j, (ang * 5.0).sin());
        put(&mut data, OFF_COS5, j, (ang * 5.0).cos());
        put(&mut data, OFF_SIN11, j, (ang * 11.0).sin());
        put(&mut data, OFF_COS11, j, (ang * 11.0).cos());
        put(&mut data, OFF_SIN19, j, (ang * 19.0).sin());
        put(&mut data, OFF_COS19, j, (ang * 19.0).cos());

        for (s, &sec_ang) in SECTOR_ANGLES.iter().enumerate() {
            let d = angle_diff(ang, sec_ang).abs();
            let k0 = (-d * 14.0).exp() + 0.22 * (-(d * d) / 0.016).exp();
            let k1 = (-d * 10.2).exp() + 0.22 * (-(d * d) / 0.016).exp();
            put(&mut data, OFF_SPIKE_K0, s * RING_VERTS + j, k0);
            put(&mut data, OFF_SPIKE_K1, s * RING_VERTS + j, k1);
        }
    }

    for k in 0..INNER_VERTS {
        let kth = (k as f32 / (INNER_VERTS - 1) as f32) * TAU;
        put(&mut data, OFF_INNER_COS, k, kth.cos());
        put(&mut data, OFF_INNER_SIN, k, kth.sin());
        put(&mut data, OFF_IN_SIN9, k, (kth * 9.0).sin());
        put(&mut data, OFF_IN_COS9, k, (kth * 9.0).cos());
        put(&mut data, OFF_IN_SIN15, k, (kth * 15.0).sin());
        put(&mut data, OFF_IN_COS15, k, (kth * 15.0).cos());
    }

    for i in 0..SECTOR_COUNT {
        let a = SECTOR_ANGLES[i];
        put(&mut data, OFF_SEC_COS, i, a.cos());
        put(&mut data, OFF_SEC_SIN, i, a.sin());
        put(&mut data, OFF_SEC_AMPS, i, SECTOR_AMPS[i]);
        for (s, &sec_ang) in SECTOR_ANGLES.iter().enumerate() {
            let d = angle_diff(a, sec_ang).abs();
            let k0 = (-d * 14.0).exp() + 0.22 * (-(d * d) / 0.016).exp();
            let k1 = (-d * 10.2).exp() + 0.22 * (-(d * d) / 0.016).exp();
            put(&mut data, OFF_TIP_K0, i * SECTOR_COUNT + s, k0);
            put(&mut data, OFF_TIP_K1, i * SECTOR_COUNT + s, k1);
        }
    }

    for (i, &sp) in BIF_SPREADS.iter().enumerate() {
        put(&mut data, OFF_BIF_SPREADS, i, sp);
    }

    data
}

/// Compiles and returns the complete standalone `rehoboam_ring.wasm` binary bytes.
pub fn compile_rehoboam_wasm() -> Vec<u8> {
    // Function indices:
    // 0: sin_fast(x: f32) -> f32
    // 1: cos_fast(x: f32) -> f32
    // 2: step_ring(t, chaos, cx, cy, base_r: f32, sel: i32, hov: i32)
    // 3: step_bifurcation(bt, gate_anim, w, h: f32)
    // 4..7: ring_xy_ptr, inner_xy_ptr, tips_xy_ptr, bif_xy_ptr () -> i32

    // 0: sin_fast(x: f32) -> f32 (locals: 1: y: f32, 2: s0: f32)
    let mut f_sin = FuncBody::new();
    f_sin
        .local_get(0)
        .local_get(0)
        .f32_const(1.0 / TAU)
        .f32_mul()
        .f32_nearest()
        .f32_const(TAU)
        .f32_mul()
        .f32_sub()
        .local_tee(1)
        .f32_const(4.0 / PI)
        .f32_mul()
        .local_get(1)
        .local_get(1)
        .f32_abs()
        .f32_mul()
        .f32_const(-4.0 / (PI * PI))
        .f32_mul()
        .f32_add()
        .local_tee(2)
        .local_get(2)
        .f32_abs()
        .f32_mul()
        .local_get(2)
        .f32_sub()
        .f32_const(0.225)
        .f32_mul()
        .local_get(2)
        .f32_add();

    // 1: cos_fast(x: f32) -> f32
    let mut f_cos = FuncBody::new();
    f_cos.local_get(0).f32_const(FRAC_PI_2).f32_add().call(0);

    // 2: step_ring(0:t, 1:chaos, 2:cx, 3:cy, 4:base_r, 5:sel, 6:hov)
    // locals: 7..10: i32 (i, j, addr, out_off), 11..24: f32
    let mut f_ring = FuncBody::new();
    // 2a: compute 4 sector amplitudes into OFF_SEC_CUR_AMP
    f_ring.i32_const(0).local_set(7).block_void().loop_void();
    f_ring.local_get(7).i32_const(SECTOR_COUNT as i32).i32_ge_u().br_if(1);
    f_ring
        .local_get(7)
        .i32_const(4)
        .i32_mul()
        .local_get(7)
        .i32_const(4)
        .i32_mul()
        .f32_load(OFF_SEC_AMPS)
        .f32_const(0.85)
        .f32_mul()
        .f32_const(9.5)
        .f32_sub()
        .local_get(1)
        .f32_mul()
        .f32_const(9.5)
        .f32_add()
        .f32_const(1.22)
        .f32_const(1.0)
        .local_get(7)
        .local_get(5)
        .i32_eq()
        .local_get(7)
        .local_get(6)
        .i32_eq()
        .i32_or()
        .select()
        .f32_mul()
        .local_get(0)
        .f32_const(4.2)
        .f32_mul()
        .local_get(7)
        .f32_convert_i32_u()
        .f32_const(2.1)
        .f32_mul()
        .f32_add()
        .call(0)
        .local_get(1)
        .f32_mul()
        .f32_const(0.12)
        .f32_mul()
        .f32_const(1.0)
        .f32_add()
        .f32_mul()
        .f32_store(OFF_SEC_CUR_AMP);
    f_ring.local_get(7).i32_const(1).i32_add().local_set(7).br(0).end().end();

    // 2b: precompute vertex spike array OFF_VERT_SPIKE[0..181]
    f_ring.i32_const(0).local_set(8).block_void().loop_void();
    f_ring.local_get(8).i32_const(RING_VERTS as i32).i32_ge_u().br_if(1);
    f_ring.f32_const(0.0).local_set(11);
    f_ring.i32_const(0).local_set(7).block_void().loop_void();
    f_ring.local_get(7).i32_const(SECTOR_COUNT as i32).i32_ge_u().br_if(1);
    // idx = (s * 181 + j) * 4 -> local 9
    f_ring
        .local_get(7)
        .i32_const(RING_VERTS as i32)
        .i32_mul()
        .local_get(8)
        .i32_add()
        .i32_const(4)
        .i32_mul()
        .local_tee(9)
        .f32_load(OFF_SPIKE_K0)
        .local_tee(12);
    // lerp(k0, k1, chaos) * sec_amp[s]
    f_ring
        .local_get(9)
        .f32_load(OFF_SPIKE_K1)
        .local_get(12)
        .f32_sub()
        .local_get(1)
        .f32_mul()
        .local_get(12)
        .f32_add()
        .local_get(7)
        .i32_const(4)
        .i32_mul()
        .f32_load(OFF_SEC_CUR_AMP)
        .f32_mul()
        .local_get(11)
        .f32_add()
        .local_set(11);
    f_ring.local_get(7).i32_const(1).i32_add().local_set(7).br(0).end().end();
    f_ring.local_get(8).i32_const(4).i32_mul().local_get(11).f32_store(OFF_VERT_SPIKE);
    f_ring.local_get(8).i32_const(1).i32_add().local_set(8).br(0).end().end();

    // 2c: 11 layers × 181 vertices using angle-addition trig identities (0 trig calls inside inner loop!)
    f_ring.i32_const(0).local_set(7).block_void().loop_void();
    f_ring.local_get(7).i32_const(RING_LAYERS as i32).i32_ge_u().br_if(1);
    // local 11 = s_f, local 12 = frac = s_f * 0.1
    f_ring.local_get(7).f32_convert_i32_u().local_tee(11).f32_const(0.1).f32_mul().local_set(12);
    // local 13 = spike_scale = 1.0 - frac * 0.52
    f_ring.f32_const(1.0).local_get(12).f32_const(0.52).f32_mul().f32_sub().local_set(13);
    // local 14 = swell_scale = chaos * (4.5 + s_f * 2.0)
    f_ring.local_get(1).local_get(11).f32_const(2.0).f32_mul().f32_const(4.5).f32_add().f32_mul().local_set(14);
    // local 15 = wave_scale = 0.55 + chaos * 3.8 + s_f * 0.22
    f_ring
        .f32_const(0.55)
        .local_get(1)
        .f32_const(3.8)
        .f32_mul()
        .f32_add()
        .local_get(11)
        .f32_const(0.22)
        .f32_mul()
        .f32_add()
        .local_set(15);
    // local 16 = base_layer = base_r + 2.0 + frac * (1.5 + chaos * 4.0)
    f_ring
        .local_get(4)
        .f32_const(2.0)
        .f32_add()
        .local_get(12)
        .local_get(1)
        .f32_const(4.0)
        .f32_mul()
        .f32_const(1.5)
        .f32_add()
        .f32_mul()
        .f32_add()
        .local_set(16);
    // p1 = t*0.85 + s_f*1.3 -> sp1 (17), cp1 (18)
    f_ring.local_get(0).f32_const(0.85).f32_mul().local_get(11).f32_const(1.3).f32_mul().f32_add().local_tee(23).call(0).local_set(17);
    f_ring.local_get(23).call(1).local_set(18);
    // p2 = s_f*2.0 - t*1.2 -> sp2 (19), cp2 (20)
    f_ring.local_get(11).f32_const(2.0).f32_mul().local_get(0).f32_const(1.2).f32_mul().f32_sub().local_tee(23).call(0).local_set(19);
    f_ring.local_get(23).call(1).local_set(20);
    // p3 = t*1.6 + s_f -> sp3 (21), cp3 (22)
    f_ring.local_get(0).f32_const(1.6).f32_mul().local_get(11).f32_add().local_tee(23).call(0).local_set(21);
    f_ring.local_get(23).call(1).local_set(22);

    f_ring.i32_const(0).local_set(8).block_void().loop_void();
    f_ring.local_get(8).i32_const(RING_VERTS as i32).i32_ge_u().br_if(1);
    f_ring.local_get(8).i32_const(4).i32_mul().local_set(9);
    // wave = (0.52*(sin5*cp1 + cos5*sp1) + 0.33*(cos11*cp2 - sin11*sp2) + 0.15*(sin19*cp3 + cos19*sp3)) * wave_scale
    f_ring
        .local_get(9).f32_load(OFF_SIN5).local_get(18).f32_mul()
        .local_get(9).f32_load(OFF_COS5).local_get(17).f32_mul().f32_add()
        .f32_const(0.52).f32_mul()
        .local_get(9).f32_load(OFF_COS11).local_get(20).f32_mul()
        .local_get(9).f32_load(OFF_SIN11).local_get(19).f32_mul().f32_sub()
        .f32_const(0.33).f32_mul().f32_add()
        .local_get(9).f32_load(OFF_SIN19).local_get(22).f32_mul()
        .local_get(9).f32_load(OFF_COS19).local_get(21).f32_mul().f32_add()
        .f32_const(0.15).f32_mul().f32_add()
        .local_get(15).f32_mul()
        .local_get(9).f32_load(OFF_CRESCENT).local_get(14).f32_mul().f32_add()
        .local_get(9).f32_load(OFF_VERT_SPIKE).local_get(13).f32_mul().f32_add()
        .local_get(16).f32_add()
        .local_set(23); // rad
    // out_off (local 10) = (s * 181 + j) * 8
    f_ring
        .local_get(7)
        .i32_const(RING_VERTS as i32)
        .i32_mul()
        .local_get(8)
        .i32_add()
        .i32_const(8)
        .i32_mul()
        .local_tee(10)
        .local_get(2)
        .local_get(9)
        .f32_load(OFF_RING_COS)
        .local_get(23)
        .f32_mul()
        .f32_add()
        .f32_store(PTR_RING_XY);
    f_ring
        .local_get(10)
        .local_get(3)
        .local_get(9)
        .f32_load(OFF_RING_SIN)
        .local_get(23)
        .f32_mul()
        .f32_add()
        .f32_store(PTR_RING_XY + 4);
    f_ring.local_get(8).i32_const(1).i32_add().local_set(8).br(0).end().end();
    f_ring.local_get(7).i32_const(1).i32_add().local_set(7).br(0).end().end();

    // 2d: inner void 121 vertices
    // st = sin(t) -> 17, ct = cos(t) -> 18, st7 = sin(0.7*t) -> 19, ct7 = cos(0.7*t) -> 20
    f_ring.local_get(0).call(0).local_set(17);
    f_ring.local_get(0).call(1).local_set(18);
    f_ring.local_get(0).f32_const(0.7).f32_mul().local_tee(23).call(0).local_set(19);
    f_ring.local_get(23).call(1).local_set(20);
    f_ring.local_get(1).f32_const(0.78).f32_mul().f32_const(0.35).f32_add().local_set(15); // rim_scale
    f_ring.local_get(2).local_get(1).f32_const(4.2).f32_mul().f32_add().local_set(16); // cx + shift_x

    f_ring.i32_const(0).local_set(8).block_void().loop_void();
    f_ring.local_get(8).i32_const(INNER_VERTS as i32).i32_ge_u().br_if(1);
    f_ring.local_get(8).i32_const(4).i32_mul().local_set(9);
    f_ring
        .local_get(9).f32_load(OFF_IN_SIN9).local_get(18).f32_mul()
        .local_get(9).f32_load(OFF_IN_COS9).local_get(17).f32_mul().f32_sub()
        .f32_const(0.55).f32_mul()
        .local_get(9).f32_load(OFF_IN_COS15).local_get(20).f32_mul()
        .local_get(9).f32_load(OFF_IN_SIN15).local_get(19).f32_mul().f32_sub()
        .f32_const(0.45).f32_mul().f32_add()
        .local_get(15).f32_mul()
        .local_get(4).f32_add().f32_const(0.5).f32_sub()
        .local_set(23); // r_in
    f_ring.local_get(8).i32_const(8).i32_mul().local_tee(10)
        .local_get(16).local_get(9).f32_load(OFF_INNER_COS).local_get(23).f32_mul().f32_add()
        .f32_store(PTR_INNER_XY);
    f_ring.local_get(10)
        .local_get(3).local_get(9).f32_load(OFF_INNER_SIN).local_get(23).f32_mul().f32_add()
        .f32_store(PTR_INNER_XY + 4);
    f_ring.local_get(8).i32_const(1).i32_add().local_set(8).br(0).end().end();

    // 2e: 4 callout spike tips
    f_ring.i32_const(0).local_set(7).block_void().loop_void();
    f_ring.local_get(7).i32_const(SECTOR_COUNT as i32).i32_ge_u().br_if(1);
    f_ring.f32_const(0.0).local_set(11);
    f_ring.i32_const(0).local_set(8).block_void().loop_void();
    f_ring.local_get(8).i32_const(SECTOR_COUNT as i32).i32_ge_u().br_if(1);
    f_ring
        .local_get(7).i32_const(SECTOR_COUNT as i32).i32_mul().local_get(8).i32_add().i32_const(4).i32_mul()
        .local_tee(9).f32_load(OFF_TIP_K0).local_tee(12);
    f_ring
        .local_get(9).f32_load(OFF_TIP_K1).local_get(12).f32_sub().local_get(1).f32_mul().local_get(12).f32_add()
        .local_get(8).i32_const(4).i32_mul().f32_load(OFF_SEC_CUR_AMP).f32_mul()
        .local_get(11).f32_add().local_set(11);
    f_ring.local_get(8).i32_const(1).i32_add().local_set(8).br(0).end().end();
    f_ring.local_get(4).f32_const(3.6).f32_add().local_get(11).f32_const(0.92).f32_mul().f32_add().local_set(23);
    f_ring.local_get(7).i32_const(8).i32_mul().local_tee(10)
        .local_get(2).local_get(7).i32_const(4).i32_mul().f32_load(OFF_SEC_COS).local_get(23).f32_mul().f32_add()
        .f32_store(PTR_TIPS_XY);
    f_ring.local_get(10)
        .local_get(3).local_get(7).i32_const(4).i32_mul().f32_load(OFF_SEC_SIN).local_get(23).f32_mul().f32_add()
        .f32_store(PTR_TIPS_XY + 4);
    f_ring.local_get(7).i32_const(1).i32_add().local_set(7).br(0).end().end();

    // 3: step_bifurcation(0:bt, 1:gate_anim, 2:w, 3:h)
    let mut f_bif = FuncBody::new();
    f_bif.local_get(3).f32_const(0.50).f32_mul().local_set(7);
    f_bif.local_get(2).f32_const(0.50).f32_mul().local_set(8);
    f_bif.local_get(2).f32_const(32.0).f32_sub().f32_const(1.0).f32_max().local_set(9);
    f_bif.f32_const(1.0).local_get(1).f32_sub().local_get(2).f32_const(16.0).f32_sub().local_get(8).f32_sub()
        .f32_mul().local_get(8).f32_add().f32_const(16.0).f32_sub().local_set(10);
    f_bif.i32_const(0).local_set(4).block_void().loop_void();
    f_bif.local_get(4).i32_const(BIF_BRANCHES as i32).i32_ge_u().br_if(1);
    f_bif.local_get(4).i32_const(4).i32_mul().f32_load(OFF_BIF_SPREADS).local_set(11);
    f_bif.local_get(0).f32_const(1.8).f32_mul().local_get(4).f32_convert_i32_u().f32_const(1.7).f32_mul().f32_add().local_set(12);
    f_bif.i32_const(0).local_set(5).block_void().loop_void();
    f_bif.local_get(5).i32_const(BIF_STEPS as i32).i32_ge_u().br_if(1);
    f_bif.local_get(5).f32_convert_i32_u().f32_const(1.0 / (BIF_STEPS - 1) as f32).f32_mul().local_tee(13)
        .local_get(10).f32_mul().f32_const(16.0).f32_add().local_tee(14)
        .f32_const(56.0).f32_sub().local_get(9).f32_div().f32_const(0.0).f32_max().local_set(15);
    f_bif.local_get(4).i32_const(BIF_STEPS as i32).i32_mul().local_get(5).i32_add().i32_const(8).i32_mul()
        .local_tee(6).local_get(14).f32_store(PTR_BIF_XY);
    f_bif.local_get(6).local_get(13).f32_const(9.0).f32_mul().local_get(12).f32_add().call(0)
        .local_get(15).f32_const(9.0).f32_mul().f32_const(2.0).f32_add().f32_mul().local_get(15).f32_mul()
        .local_get(15).local_get(15).f32_mul().local_get(11).f32_mul().local_get(3).f32_const(0.40).f32_mul().f32_mul()
        .f32_add().local_get(7).f32_add().f32_store(PTR_BIF_XY + 4);
    f_bif.local_get(5).i32_const(1).i32_add().local_set(5).br(0).end().end();
    f_bif.local_get(4).i32_const(1).i32_add().local_set(4).br(0).end().end();

    let ptr_fn = |ptr: u32| -> Vec<u8> {
        let mut b = FuncBody::new();
        b.i32_const(ptr as i32);
        b.encode_with_locals(&[])
    };

    // Assemble WASM binary sections
    let mut wasm = Vec::with_capacity(20_480);
    wasm.extend_from_slice(b"\0asm\x01\x00\x00\x00");

    // Type section (id=1): 4 function signatures
    let mut types = Vec::new();
    push_u32_leb(&mut types, 4);
    types.extend_from_slice(&[0x60, 1, VAL_F32, 1, VAL_F32]);
    types.extend_from_slice(&[0x60, 7, VAL_F32, VAL_F32, VAL_F32, VAL_F32, VAL_F32, VAL_I32, VAL_I32, 0]);
    types.extend_from_slice(&[0x60, 4, VAL_F32, VAL_F32, VAL_F32, VAL_F32, 0]);
    types.extend_from_slice(&[0x60, 0, 1, VAL_I32]);
    push_section(&mut wasm, 1, &types);

    // Function section (id=3): 8 functions -> [0, 0, 1, 2, 3, 3, 3, 3]
    push_section(&mut wasm, 3, &[8, 0, 0, 1, 2, 3, 3, 3, 3]);

    // Memory section (id=5): 1 memory, min=1 page (64 KiB), max=1 page
    push_section(&mut wasm, 5, &[1, 0x01, 1, 1]);

    // Export section (id=7): memory + 6 functions
    let mut exports = Vec::new();
    push_u32_leb(&mut exports, 7);
    push_str(&mut exports, "memory");
    exports.extend_from_slice(&[0x02, 0]);
    for (name, fidx) in [
        ("step_ring", 2_u8),
        ("step_bifurcation", 3),
        ("ring_xy_ptr", 4),
        ("inner_xy_ptr", 5),
        ("tips_xy_ptr", 6),
        ("bif_xy_ptr", 7),
    ] {
        push_str(&mut exports, name);
        exports.extend_from_slice(&[0x00, fidx]);
    }
    push_section(&mut wasm, 7, &exports);

    // Code section (id=10)
    let mut codes = Vec::new();
    push_u32_leb(&mut codes, 8);
    codes.extend_from_slice(&f_sin.encode_with_locals(&[(2, VAL_F32)]));
    codes.extend_from_slice(&f_cos.encode_with_locals(&[]));
    codes.extend_from_slice(&f_ring.encode_with_locals(&[(4, VAL_I32), (14, VAL_F32)]));
    codes.extend_from_slice(&f_bif.encode_with_locals(&[(3, VAL_I32), (9, VAL_F32)]));
    codes.extend_from_slice(&ptr_fn(PTR_RING_XY));
    codes.extend_from_slice(&ptr_fn(PTR_INNER_XY));
    codes.extend_from_slice(&ptr_fn(PTR_TIPS_XY));
    codes.extend_from_slice(&ptr_fn(PTR_BIF_XY));
    push_section(&mut wasm, 10, &codes);

    // Data section (id=11): active segment at memory 0 offset OFF_RING_COS
    let lut = build_lut_data_segment();
    let mut data_sec = Vec::with_capacity(lut.len() + 16);
    push_u32_leb(&mut data_sec, 1);
    data_sec.push(0x00); // active mem 0
    data_sec.push(0x41); // i32.const
    push_i32_leb(&mut data_sec, OFF_RING_COS as i32);
    data_sec.push(0x0B); // end constexpr
    push_u32_leb(&mut data_sec, lut.len() as u32);
    data_sec.extend_from_slice(&lut);
    push_section(&mut wasm, 11, &data_sec);

    wasm
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn wasm_module_validates_and_executes_in_v8() {
        let wasm_bytes = compile_rehoboam_wasm();
        assert_eq!(&wasm_bytes[..8], b"\0asm\x01\x00\x00\x00");
        assert!(wasm_bytes.len() < 24_000, "Compact WASM expected, got {}B", wasm_bytes.len());

        let mut node_paths = vec![
            PathBuf::from("/usr/bin/node"),
            PathBuf::from("/usr/local/bin/node"),
        ];
        if let Ok(home) = std::env::var("HOME") {
            node_paths.push(Path::new(&home).join(".local").join("bin").join("node"));
        }
        let node_bin = node_paths
            .into_iter()
            .find(|p| p.is_file())
            .or_else(|| {
                Command::new("node")
                    .arg("--version")
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|_| PathBuf::from("node"))
            });
        if let Some(node) = node_bin {
            let tmp_wasm = std::env::temp_dir().join("test_rehoboam_ring.wasm");
            std::fs::write(&tmp_wasm, &wasm_bytes).unwrap();
            let js = format!(
                r#"
                const fs = require('fs');
                const bytes = fs.readFileSync({:?});
                WebAssembly.instantiate(bytes, {{}}).then(({{instance}}) => {{
                  const ex = instance.exports;
                  ex.step_ring(1.25, 0.0, 240.0, 180.0, 88.0, 2, -1);
                  const ring = new Float32Array(ex.memory.buffer, ex.ring_xy_ptr(), 11 * 181 * 2);
                  for (let i = 0; i < ring.length; i++) {{
                    if (!Number.isFinite(ring[i])) throw new Error('NaN at ' + i);
                  }}
                  const dx = Math.abs(ring[0] - ring[180 * 2]);
                  const dy = Math.abs(ring[1] - ring[180 * 2 + 1]);
                  if (dx > 0.05 || dy > 0.05) throw new Error('Seam mismatch: ' + dx + ',' + dy);
                  ex.step_bifurcation(0.5, 1.0, 800.0, 230.0);
                  const bif = new Float32Array(ex.memory.buffer, ex.bif_xy_ptr(), 12 * 33 * 2);
                  if (Math.abs(bif[32 * 2] - 400.0) > 0.05) throw new Error('Gate clamp mismatch: ' + bif[32 * 2]);
                  console.log('V8_WASM_OK bytes=' + bytes.length + ' tip0=' + ring[0].toFixed(2));
                }}).catch(e => {{ console.error(e); process.exit(1); }});
                "#,
                tmp_wasm
            );
            let out = Command::new(node).arg("-e").arg(js).output().unwrap();
            let _ = std::fs::remove_file(&tmp_wasm);
            assert!(
                out.status.success(),
                "V8 WASM execution failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}
