//! Gives egui what is drawn. A pipeline of our own in wgpu would take the place of this file alone
//! (D-147).

use std::sync::Arc;

use egui::epaint::{RectShape, Vertex};
use egui::{Mesh, Painter, Shape, Stroke, StrokeKind, pos2};

use super::scene::{Face, Piece};
use crate::look;

/// The dashes around what the shown Commit lacks, and what is free between them.
const DASH: f32 = 5.0;
/// How wide the line is that smooths the edge of a solid.
const SMOOTH: f32 = 1.0;
/// How round the corners of the ground of a name are.
const ROUND: f32 = 4.0;

pub(super) fn paint(painter: &Painter, pieces: Vec<Piece>) {
    // All of them first: egui waits for itself if a text is laid out while it takes shapes.
    let shapes = pieces.into_iter().flat_map(|piece| shapes(painter, piece));
    let shapes: Vec<_> = shapes.collect();
    painter.extend(shapes);
}

fn shapes(painter: &Painter, piece: Piece) -> Vec<Shape> {
    match piece {
        Piece::Flat { outline, fill } => {
            vec![Shape::convex_polygon(outline, fill, Stroke::NONE)]
        }
        Piece::Solid {
            faces,
            silhouette,
            edge,
        } => vec![
            // egui smooths the edges of a line and not those of a mesh.
            Shape::closed_line(silhouette, Stroke::new(SMOOTH, edge)),
            Shape::Mesh(Arc::new(without_gaps(&faces))),
        ],
        Piece::Line {
            points,
            width,
            colour,
            is_dashed,
        } => {
            let stroke = Stroke::new(width, colour);
            let mut shapes = vec![];
            for line in points {
                if is_dashed {
                    Shape::dashed_line_many(&line, stroke, DASH, DASH, &mut shapes);
                } else {
                    shapes.push(Shape::line_segment(line, stroke));
                }
            }
            shapes
        }
        Piece::Around {
            points,
            width,
            colour,
        } => vec![Shape::closed_line(points, Stroke::new(width, colour))],
        Piece::Ground(place) => {
            let edge = Stroke::new(1.0, look::SHEET_EDGE);
            let ground = RectShape::new(place, ROUND, look::MAP, edge, StrokeKind::Inside);
            vec![ground.into()]
        }
        Piece::Text { at, job } => {
            vec![Shape::galley(at, painter.layout_job(job), look::ON_MAP)]
        }
    }
}

/// The faces in one mesh. Two that share an edge have the same two points there, so that no pixel is
/// drawn twice or not at all.
fn without_gaps(faces: &[Face]) -> Mesh {
    let mut mesh = Mesh::default();
    for face in faces {
        let first = mesh.vertices.len() as u32;
        let corners = face.outline.iter().map(|point| Vertex {
            pos: *point,
            uv: pos2(0.0, 0.0),
            color: face.fill,
        });
        mesh.vertices.extend(corners);
        for last in 2..face.outline.len() as u32 {
            mesh.add_triangle(first, first + last - 1, first + last);
        }
    }
    mesh
}
