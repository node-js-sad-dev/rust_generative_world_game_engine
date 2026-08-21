pub fn add_vec3(a: &mut [f32; 3], b: [f32; 3]) {
    for (a_value, b_value) in a.iter_mut().zip(b) {
        *a_value += b_value;
    }
}
