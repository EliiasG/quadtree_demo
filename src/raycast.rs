pub const S_MAX: usize = 23;

pub enum QuadTreeNode {
    Empty,
    Solid,
    Parent(Box<[QuadTreeNode; 4]>),
}

pub struct Ray {
    pub origin: (f32, f32),
    pub direction: (f32, f32),
}

pub struct RayCastResult {
    pub hit: Option<f32>,
    // for debug purposes, should not be included for a gpu raytracer
    pub points: Vec<f32>,
}

pub fn raycast(tree: &QuadTreeNode, ray: Ray) -> RayCastResult {
    let invX = 1.0 / ray.direction.0;
    let invY = 1.0 / ray.direction.1;
    let offsetX = -ray.origin.0 / ray.direction.0;
    let offsetY = -ray.origin.1 / ray.direction.1;
    let mut parent = tree;
    let mut tx0 = offsetX;
    let mut tx1 = invX + offsetX;
    let mut ty0 = offsetY;
    let mut ty1 = invY + offsetY;
    if tx0 > tx1 {
        (tx0, tx1) = (tx1, tx0);
    }
    if ty0 > ty1 {
        (ty0, ty1) = (ty1, ty0);
    }
    let mut t_min = tx0.max(ty0);
    let mut t_max = tx1.min(ty1);

    t_min = t_min.max(0.0);
    t_max = t_max.min(1.0);
    let enter = (
        ray.origin.0 + ray.direction.0 * t_min,
        ray.origin.1 + ray.direction.1 * t_min,
    );
    if t_max < t_min {
        return RayCastResult {
            hit: None,
            points: Vec::new(),
        };
    }
    let mut idx = if enter.0 > 0.5 { 0b10 } else { 0b00 } | if enter.1 > 0.5 { 0b01 } else { 0b00 };
    let mut stack = [tree; S_MAX];
    loop {}
    RayCastResult {
        hit: Some(t_max),
        points: vec![t_min],
    }
}
