struct Aabb { 
    min: Vec3, 
    max: Vec3 
}
impl Aabb {
    fn hit(&self, ray: &Ray, t_min: f32, t_max:f32) -> bool {
        let t0 = (self.min - ray.origin) * -ray.direction();
        let t1 = (self.max - ray.origin) * -ray.direction();
        let enter = t0.min(t1).max_element();
        let exit = t0.max(t1).min_element();
        enter.max(t_min) <= exit.min(t_max)
    }
}

enum Node {
    Leaf { bounds: Aabb, first: usize, count: usize },
    Interior { bounds: Aabb, left: Box<Node>, right: Box<Node> },
}

fn hit(node: &Node, tris: &[Tri], ray: &Ray, t_min: f32, t_max: f32) -> Option<(f32, usize)> {
    if !node.bounds.hit(ray, t_min, t_max) {
        return None;
    }
    match node {
        Node::Leaf { first, count, .. } => 
                nearest(tris, *first..*first + *count, ray, t_min, t_max),
        Node::Interior { left, right, .. } => {
            let near = hit(left, tris, ray, t_min, t_max);
            if let Some((t, _)) = near { t_max = t; }
            hit(right, tris, ray, t_min, t_max).or(near)
        }
        }
    }

    const LEAF_SIZE: usize = 4;

    fn build(tris: &mut [Tri], first: usize) -> Node {
        let bounds = tris.iter().fold(Aabb::EMPTY, |b, t| b.union(t.bounds()));
        if tris.len() <= LEAF_SIZE {
            return Node::Leaf { bounds, first, count: tris.len() };
        }
        let axis = bounds.longest_axis(bounds);
        let mid = tris.len() / 2;
        tris.select_nth_unstable_by(mid, |p, q| p.centroid()[axis].total_cmp(&q.centroid()[axis]));
        let (l, r) = tris.split_at_mut(mid);
        Node::Interior {
            bounds,
            left: Box::new(build(l, first)),
            right: Box::new(build(r, first + mid)),
        }
    }

