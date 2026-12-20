use delaunay_core::{generate, triangulate, voronoi_edges, Distribution, Point, MAX_POINTS};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct MeshJson {
    points: Vec<Point>,
    triangles: Vec<[usize; 3]>,
    hull: Vec<Point>,
    circumcenters: Vec<[f64; 2]>,
    voronoi: Vec<[[f64; 2]; 2]>,
}

#[wasm_bindgen]
pub fn generate_points(seed: u64, distribution: u8, n: usize) -> Result<JsValue, JsValue> {
    let dist = match distribution {
        0 => Distribution::Uniform,
        1 => Distribution::Circle,
        2 => Distribution::Clusters,
        _ => return Err(JsValue::from_str("unknown distribution")),
    };
    if n > MAX_POINTS {
        return Err(JsValue::from_str(&format!(
            "refusing to generate {n} points; the limit is {MAX_POINTS}"
        )));
    }
    let pts = generate(seed, dist, n, 800);
    serde_wasm_bindgen::to_value(&pts).map_err(|e| e.into())
}

fn mesh_json(pts: &[Point]) -> MeshJson {
    let mesh = triangulate(pts);
    let (centers, edges) = voronoi_edges(&mesh, 80.0);
    MeshJson {
        points: mesh.points,
        triangles: mesh.triangles.iter().map(|t| t.v).collect(),
        hull: mesh.hull,
        circumcenters: centers.into_iter().map(|c| [c.x, c.y]).collect(),
        voronoi: edges.into_iter().map(|e| [e.a, e.b]).collect(),
    }
}

#[wasm_bindgen]
pub fn build_mesh(points: JsValue) -> Result<JsValue, JsValue> {
    let pts: Vec<Point> = serde_wasm_bindgen::from_value(points)?;
    if pts.len() > MAX_POINTS {
        return Err(JsValue::from_str(&format!(
            "refusing to triangulate {} points; the limit is {MAX_POINTS}",
            pts.len()
        )));
    }
    let payload = mesh_json(&pts);
    serde_wasm_bindgen::to_value(&payload).map_err(|e| e.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_same_empty_dual(pts: &[Point]) {
        let payload = mesh_json(pts);
        let mesh = triangulate(pts);
        assert!(payload.triangles.is_empty());
        assert!(payload.circumcenters.is_empty());
        assert!(payload.voronoi.is_empty());
        assert_eq!(payload.points, mesh.points);
        assert_eq!(payload.hull, mesh.hull);
        assert!(mesh.triangles.is_empty());
    }

    #[test]
    fn empty_site_list_matches_core() {
        assert_same_empty_dual(&[]);
    }

    #[test]
    fn one_point_matches_core() {
        assert_same_empty_dual(&[Point::new(3, 4)]);
    }
}
