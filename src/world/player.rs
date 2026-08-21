use crate::math::add_vec3;

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

impl PlayerState {
    pub fn new(position: [f32; 3]) -> Self {
        Self {
            position,
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
        }
    }

    pub fn move_by(&mut self, delta: [f32; 3]) {
        add_vec3(&mut self.position, delta);
    }

    pub fn set_velocity(&mut self, velocity: [f32; 3]) {
        self.velocity = velocity;
    }

    pub fn apply_velocity(&mut self, dt: f32) {
        let velocity_changes = self.velocity.map(|item| item * dt);
        add_vec3(&mut self.position, velocity_changes);
    }

    pub fn set_look(&mut self, yaw: f32, pitch: f32) {
        self.yaw = yaw;
        self.pitch = pitch;
    }
}

pub struct Player {
    state: PlayerState,
}

impl Player {
    pub fn new(state: PlayerState) -> Self {
        Self { state }
    }

    pub fn state(&self) -> &PlayerState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut PlayerState {
        &mut self.state
    }
}
