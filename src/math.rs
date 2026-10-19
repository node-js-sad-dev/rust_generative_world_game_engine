use nalgebra::{Vector2, Vector3};

pub fn add_vec3(a: &mut [f32; 3], b: [f32; 3]) {
    for (a_value, b_value) in a.iter_mut().zip(b) {
        *a_value += b_value;
    }
}

pub fn displacement2(from: Vector2<f32>, to: Vector2<f32>) -> Vector2<f32> {
    to - from
}

pub fn advance3(position: Vector3<f32>, velocity: Vector3<f32>, dt: f32) -> Vector3<f32> {
    position + (velocity * dt)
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

    #[test]
    fn nalgebra_vector_helpers_work() {
        let from = Vector2::new(1.0, 2.0);
        let to = Vector2::new(4.0, 6.0);

        assert_eq!(displacement2(from, to), Vector2::new(3.0, 4.0));
        assert_eq!(displacement2(to, from), Vector2::new(-3.0, -4.0));
        assert_eq!(displacement2(from, from), Vector2::zeros());
        assert_eq!(Vector2::new(3.0, 4.0).norm(), 5.0);

        let position = Vector3::new(10.0, 2.0, -4.0);
        let velocity = Vector3::new(2.0, 0.0, -6.0);

        assert_eq!(
            advance3(position, velocity, 0.5),
            Vector3::new(11.0, 2.0, -7.0)
        );
        assert_eq!(advance3(position, velocity, 0.0), position);
        assert_eq!(advance3(position, Vector3::zeros(), 0.5), position);
    }
}
