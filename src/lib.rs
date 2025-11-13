#![feature(portable_simd)]
use std::simd::f32x4;
use std::time::Instant;

pub fn div_scalar(a: &[f32], b: &[f32], result: &mut [f32]) {
    // Your implementation: element-by-element division
    for i in 0..a.len() {
        result[i] = a[i] / b[i];
    }
}

pub fn div_simd(a: &[f32], b: &[f32], result: &mut [f32]) {
     for i in (0..a.len()).step_by(4) {
        let a_chunk = f32x4::from_slice(&a[i..i+4]);
        let b_chunk = f32x4::from_slice(&b[i..i+4]);
        let res_chunk = a_chunk / b_chunk;
        res_chunk.copy_to_slice(&mut result[i..i+4]);
    }
}

pub fn mul_scalar(a: &[f32], b: &[f32], result: &mut [f32]) { 
    for i in 0..a.len() {
        result[i] = a[i] * b[i];
    }
}

pub fn mul_simd(a: &[f32], b: &[f32], result: &mut [f32]) {
   for i in (0..a.len()).step_by(4) {
        let a_chunk = f32x4::from_slice(&a[i..i+4]);
        let b_chunk = f32x4::from_slice(&b[i..i+4]);
        let res_chunk = a_chunk * b_chunk;
        res_chunk.copy_to_slice(&mut result[i..i+4]);
    }
}

