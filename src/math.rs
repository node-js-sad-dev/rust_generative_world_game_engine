pub fn add_vec3(a: &mut [f32; 3], b: [f32; 3]) {
    for (a_value, b_value) in a.iter_mut().zip(b) {
        *a_value += b_value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_vec3_sum_test() {
        let mut vec_1: [f32; 3] = [1f32, 2f32, 3f32];
        let vec_2: [f32; 3] = [4f32, 5f32, 6f32];

        add_vec3(&mut vec_1, vec_2);

        let control: [f32; 3] = [5f32, 7f32, 9f32];

        assert_eq!(vec_1, control)
    }

    #[test]
    fn add_vec3_empty_vec_addition_test() {
        let mut vec_1: [f32; 3] = [1f32, 2f32, 3f32];
        let vec_2: [f32; 3] = [0f32, 0f32, 0f32];

        add_vec3(&mut vec_1, vec_2);

        let control: [f32; 3] = [1f32, 2f32, 3f32];

        assert_eq!(vec_1, control)
    }

    #[test]
    fn add_vec3_negative_vec_addition_test() {
        let mut vec_1: [f32; 3] = [1f32, 2f32, 3f32];
        let vec_2: [f32; 3] = [-1f32, -2f32, -3f32];

        add_vec3(&mut vec_1, vec_2);

        let control: [f32; 3] = [0f32, 0f32, 0f32];

        assert_eq!(vec_1, control)
    }
}
