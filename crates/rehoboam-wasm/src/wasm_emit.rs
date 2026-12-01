// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Minimal, deterministic WebAssembly 1.0 binary encoder (`\0asm` v1) in 100% safe Rust.

pub const VAL_I32: u8 = 0x7F;
pub const VAL_F32: u8 = 0x7D;

pub fn push_u32_leb(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if v == 0 {
            break;
        }
    }
}

pub fn push_i32_leb(out: &mut Vec<u8>, mut v: i32) {
    loop {
        let byte = (v & 0x7F) as u8;
        v >>= 7;
        let done = (v == 0 && (byte & 0x40) == 0) || (v == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

pub fn push_section(module: &mut Vec<u8>, id: u8, payload: &[u8]) {
    module.push(id);
    push_u32_leb(module, payload.len() as u32);
    module.extend_from_slice(payload);
}

pub fn push_str(out: &mut Vec<u8>, s: &str) {
    push_u32_leb(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

/// Helper for assembling a single WASM function body.
#[derive(Default)]
pub struct FuncBody {
    pub code: Vec<u8>,
}

impl FuncBody {
    pub fn new() -> Self {
        Self { code: Vec::with_capacity(256) }
    }

    pub fn local_get(&mut self, idx: u32) -> &mut Self {
        self.code.push(0x20);
        push_u32_leb(&mut self.code, idx);
        self
    }

    pub fn local_set(&mut self, idx: u32) -> &mut Self {
        self.code.push(0x21);
        push_u32_leb(&mut self.code, idx);
        self
    }

    pub fn local_tee(&mut self, idx: u32) -> &mut Self {
        self.code.push(0x22);
        push_u32_leb(&mut self.code, idx);
        self
    }

    pub fn i32_const(&mut self, v: i32) -> &mut Self {
        self.code.push(0x41);
        push_i32_leb(&mut self.code, v);
        self
    }

    pub fn f32_const(&mut self, v: f32) -> &mut Self {
        self.code.push(0x43);
        self.code.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub fn call(&mut self, func_idx: u32) -> &mut Self {
        self.code.push(0x10);
        push_u32_leb(&mut self.code, func_idx);
        self
    }

    pub fn f32_load(&mut self, offset: u32) -> &mut Self {
        self.code.push(0x2A);
        push_u32_leb(&mut self.code, 2); // align 4 bytes (2^2)
        push_u32_leb(&mut self.code, offset);
        self
    }

    pub fn f32_store(&mut self, offset: u32) -> &mut Self {
        self.code.push(0x38);
        push_u32_leb(&mut self.code, 2);
        push_u32_leb(&mut self.code, offset);
        self
    }

    pub fn i32_eq(&mut self) -> &mut Self {
        self.code.push(0x46);
        self
    }
    pub fn i32_ge_u(&mut self) -> &mut Self {
        self.code.push(0x4F);
        self
    }
    pub fn i32_add(&mut self) -> &mut Self {
        self.code.push(0x6A);
        self
    }
    pub fn i32_mul(&mut self) -> &mut Self {
        self.code.push(0x6C);
        self
    }
    pub fn i32_or(&mut self) -> &mut Self {
        self.code.push(0x72);
        self
    }
    pub fn select(&mut self) -> &mut Self {
        self.code.push(0x1B);
        self
    }

    pub fn f32_abs(&mut self) -> &mut Self {
        self.code.push(0x8B);
        self
    }
    pub fn f32_nearest(&mut self) -> &mut Self {
        self.code.push(0x90);
        self
    }
    pub fn f32_add(&mut self) -> &mut Self {
        self.code.push(0x92);
        self
    }
    pub fn f32_sub(&mut self) -> &mut Self {
        self.code.push(0x93);
        self
    }
    pub fn f32_mul(&mut self) -> &mut Self {
        self.code.push(0x94);
        self
    }
    pub fn f32_div(&mut self) -> &mut Self {
        self.code.push(0x95);
        self
    }
    pub fn f32_max(&mut self) -> &mut Self {
        self.code.push(0x97);
        self
    }
    pub fn f32_convert_i32_u(&mut self) -> &mut Self {
        self.code.push(0xB3);
        self
    }

    pub fn block_void(&mut self) -> &mut Self {
        self.code.push(0x02);
        self.code.push(0x40);
        self
    }

    pub fn loop_void(&mut self) -> &mut Self {
        self.code.push(0x03);
        self.code.push(0x40);
        self
    }

    pub fn br(&mut self, depth: u32) -> &mut Self {
        self.code.push(0x0C);
        push_u32_leb(&mut self.code, depth);
        self
    }

    pub fn br_if(&mut self, depth: u32) -> &mut Self {
        self.code.push(0x0D);
        push_u32_leb(&mut self.code, depth);
        self
    }

    pub fn end(&mut self) -> &mut Self {
        self.code.push(0x0B);
        self
    }

    pub fn encode_with_locals(&self, locals: &[(u32, u8)]) -> Vec<u8> {
        let mut body = Vec::with_capacity(self.code.len() + 16);
        push_u32_leb(&mut body, locals.len() as u32);
        for &(count, ty) in locals {
            push_u32_leb(&mut body, count);
            body.push(ty);
        }
        body.extend_from_slice(&self.code);
        body.push(0x0B); // function end
        let mut framed = Vec::with_capacity(body.len() + 4);
        push_u32_leb(&mut framed, body.len() as u32);
        framed.extend_from_slice(&body);
        framed
    }
}
