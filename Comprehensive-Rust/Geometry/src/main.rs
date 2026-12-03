// Copyright 2023 Google LLC
// SPDX-License-Identifier: Apache-2.0

// Calculate the magnitude of a vector by summing the squares of its coordinates
// and taking the square root. Use the `sqrt()` method to calculate the square
// root, like `v.sqrt()`.


fn magnitude(vec: &[f64; 3]) -> f64 {
    let mut mag: f64 = 0.0;
    for i in 0..3 {
        mag += vec[i] * vec[i];
    }

    mag.sqrt()
}

// Normalize a vector by calculating its magnitude and dividing all of its
// coordinates by that magnitude.


fn normalize(vec: &mut [f64; 3]) {
    let mag = magnitude(vec);

    for item in vec {
        *item /= mag;
    }
}

// Use the following `main` to test your work.

fn main() {
    println!("Magnitude of a unit vector: {}", magnitude(&[0.0, 1.0, 0.0]));

    let mut v = [1.0, 2.0, 9.0];
    println!("Magnitude of {v:?}: {}", magnitude(&v));
    normalize(&mut v);
    println!("Magnitude of {v:?} after normalization: {}", magnitude(&v));
}