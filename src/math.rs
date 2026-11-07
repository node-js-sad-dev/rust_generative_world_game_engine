use nalgebra::{Matrix3, Point2, Vector2, Vector3};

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

pub fn apply_transform2(transform: Matrix3<f32>, point: Point2<f32>) -> Option<Point2<f32>> {
    let homogeneous_point = point.to_homogeneous();

    let multiply_result = transform * homogeneous_point;

    Point2::from_homogeneous(multiply_result)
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

    #[test]
    fn apply_transform2_test() {
        let move_transform = Matrix3::new(1f32, 0f32, 1f32, 0f32, 1f32, 1f32, 0f32, 0f32, 1f32);
        let move_point = Point2::new(1f32, 1f32);

        let move_transformed_point = apply_transform2(move_transform, move_point).unwrap().coords;

        assert_eq!(move_transformed_point.x, 2f32);
        assert_eq!(move_transformed_point.y, 2f32);

        let no_change_transform =
            Matrix3::new(1f32, 0f32, 0f32, 0f32, 1f32, 0f32, 0f32, 0f32, 1f32);
        let no_change_point = Point2::new(1f32, 1f32);

        let no_change_transformed_point = apply_transform2(no_change_transform, no_change_point)
            .unwrap()
            .coords;

        assert_eq!(no_change_transformed_point.x, 1f32);
        assert_eq!(no_change_transformed_point.y, 1f32);

        let rotate_transform = Matrix3::new(0f32, -1f32, 0f32, 1f32, 0f32, 0f32, 0f32, 0f32, 1f32);
        let rotate_point = Point2::new(10f32, 1f32);

        let rotate_transformed_point = apply_transform2(rotate_transform, rotate_point)
            .unwrap()
            .coords;

        assert_eq!(rotate_transformed_point.x, -1f32);
        assert_eq!(rotate_transformed_point.y, 10f32);

        let scale_transform = Matrix3::new(2f32, 0f32, 0f32, 0f32, 2f32, 0f32, 0f32, 0f32, 1f32);
        let scale_point = Point2::new(1f32, 1f32);

        let scale_transformed_point = apply_transform2(scale_transform, scale_point)
            .unwrap()
            .coords;

        assert_eq!(scale_transformed_point.x, 2f32);
        assert_eq!(scale_transformed_point.y, 2f32);

        let direct_multiplication = move_transform * rotate_transform * scale_transform;
        let reversed_multiplication = scale_transform * rotate_transform * move_transform;
        let point = Point2::new(1f32, 1f32);

        assert_eq!(
            apply_transform2(direct_multiplication, point),
            Some(Point2::new(-1f32, 3f32))
        );
        assert_eq!(
            apply_transform2(reversed_multiplication, point),
            Some(Point2::new(-4f32, 4f32))
        );
    }
}
