use week6_simd_fundamentals::{div_scalar, div_simd, mul_scalar, mul_simd};
use std::time::Instant;

fn main() {
    let a = vec![8.0, 12.0, 16.0, 20.0, 24.0, 28.0, 32.0, 36.0];
    let b = vec![2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];

    let a_long = vec![8.0; 8000];  // 8000 elements, all 8.0
    let b_long = vec![2.0; 8000];

    let mut result_scalar: Vec<f32> = vec![0.0; 8];
    let scalar_now = Instant::now();
    div_scalar(&a, &b, &mut result_scalar);
    println!("Scalar (short-array div) - elapsed: {:?}", scalar_now.elapsed());
    println!("Result sum: {}", result_scalar.iter().sum::<f32>());

    let mut result_simd: Vec<f32> = vec![0.0; 8];
    let simd_now = Instant::now();
    div_simd(&a, &b, &mut result_simd);
    println!("SIMD (short-array div) - elapsed: {:?}", simd_now.elapsed());
    println!("Result sum: {}", result_simd.iter().sum::<f32>());
  
    let mut result_scalar_div_long: Vec<f32> = vec![0.0; 8_000];
    let scalar_long_now = Instant::now();
    div_scalar(&a_long, &b_long, &mut result_scalar_div_long);
    println!("Scalar (long-array div) - elapsed: {:?}", scalar_long_now.elapsed());
    println!("Result sum: {}", result_scalar_div_long.iter().sum::<f32>());

    let mut result_simd_div_long: Vec<f32> = vec![0.0; 8_000];
    let simd_long_now = Instant::now();
    div_simd(&a_long, &b_long, &mut result_simd_div_long);
    println!("SIMD (long-array div) - elapsed: {:?}", simd_long_now.elapsed());
    println!("Result sum: {}", result_simd_div_long.iter().sum::<f32>());
   
    let mut result_scalar_mul: Vec<f32> = vec![0.0; 8];
    let scalar_mul_now = Instant::now();
    mul_scalar(&a, &b, &mut result_scalar_mul);
    println!("Scalar (short-array mul) - elapsed: {:?}", scalar_mul_now.elapsed());
    println!("Result sum: {}", result_scalar_mul.iter().sum::<f32>());

    let mut result_simd_mul: Vec<f32> = vec![0.0; 8];
    let simd_mul_now = Instant::now();
    mul_simd(&a, &b, &mut result_simd_mul);
    println!("SIMD (shory-array mul) - elapsed: {:?}", simd_mul_now.elapsed());
    println!("Result sum: {}", result_simd_mul.iter().sum::<f32>());
    
    let mut result_scalar_mul_long: Vec<f32> = vec![0.0; 8_000];
    let scalar_mul_long_now = Instant::now();
    mul_scalar(&a_long, &b_long, &mut result_scalar_mul_long);
    println!("Scalar (long-array mul) - elapsed: {:?}", scalar_mul_long_now.elapsed());
    println!("Result sum: {}", result_scalar_mul_long.iter().sum::<f32>());

    let mut result_simd_mul_long: Vec<f32> = vec![0.0; 8_000];
    let simd_mul_long_now = Instant::now();
    mul_simd(&a_long, &b_long, &mut result_simd_mul_long);
    println!("SIMD (long-array mul) - elapsed: {:?}", simd_mul_long_now.elapsed());
    println!("Result sum: {}", result_simd_mul_long.iter().sum::<f32>());
}
