# SIMD Fundamentals: Theory Notes

## Section 1: Core Concepts

What is SIMD? (Single Instruction, Multiple Data)
SIMD allows us to take any scalar operations, upon each element - and convert into parallel processing of such - up to X 
operations per instruction.

Primarily focused on CPU-bound tasks to speed them up by 4 times.

Vector lanes and register width (128-bit NEON on your M-series)
When SIMD helps vs when it doesn't

- Given our 128-bit NEON register, if we take an example of f32 data, we can have up to 4 lanes of f32's to process
simultaneously.

**SIMD is Helpul**
- With contiguously-aligned data (whether that's processing arrays / slices, or for physics vectors etc.)
- Simple element-wise operations, no branching, predictable patterns

**SIMD is NOT helpful**
- Complex control flow, unpredictable branches, very small datasets (overhead > benefit)
- if data is scattered and the memory access is random (not spatial)

## Section 2: Today's Critical Discovery

Auto-vectorization: What it is and when it happens
Why your explicit SIMD was slower than "scalar" code
The overhead of explicit SIMD operations (from_slice, copy_to_slice)

Given my M1 silicon and the NEON register, Rust compiler turned out to be smart enough - thanks to LLVM - to recognize
a simple scalar looping logic for one-bny-one arithmetic operation that it auto-vectorizes into the SIMD 
instruction.

This, in turn, makes any additional chunking and loading back into the slice - form the SIMD instructions - an addiitonal overhead that
adds to already-optiized code (this is even more apparent if we run the program with a `--release` flag)

## Section 3: Lessons Learned

Debug vs Release mode (MASSIVE difference)
Dead code elimination (compiler removes unused computations)
Proper benchmarking with Criterion
black_box() to prevent over-optimization
