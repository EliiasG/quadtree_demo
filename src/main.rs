mod raycast;

use nannou::lyon::lyon_tessellation::StrokeOptions;
use nannou::prelude::*;
use raycast::*;

const RENDER_SIZE: f32 = 400.0;

fn main() {
    nannou::app(model).event(event).run();
}

struct Model {
    _window: window::Id,
    mouse: Point2,
    origin: Point2,
    tree: QuadTreeNode,
}

fn model(app: &App) -> Model {
    let _window = app.new_window().view(view).build().unwrap();
    Model {
        _window,
        mouse: vec2(0.0, 0.0),
        origin: vec2(0.0, 0.0),
        tree: QuadTreeNode::Parent(Box::new([
            QuadTreeNode::Empty,
            QuadTreeNode::Parent(Box::new([
                QuadTreeNode::Solid,
                QuadTreeNode::Parent(Box::new([
                    QuadTreeNode::Empty,
                    QuadTreeNode::Solid,
                    QuadTreeNode::Solid,
                    QuadTreeNode::Empty,
                ])),
                QuadTreeNode::Empty,
                QuadTreeNode::Empty,
            ])),
            QuadTreeNode::Parent(Box::new([
                QuadTreeNode::Solid,
                QuadTreeNode::Empty,
                QuadTreeNode::Empty,
                QuadTreeNode::Empty,
            ])),
            QuadTreeNode::Parent(Box::new([
                QuadTreeNode::Empty,
                QuadTreeNode::Empty,
                QuadTreeNode::Empty,
                QuadTreeNode::Parent(Box::new([
                    QuadTreeNode::Empty,
                    QuadTreeNode::Empty,
                    QuadTreeNode::Empty,
                    QuadTreeNode::Solid,
                ])),
            ])),
        ])),
    }
}

fn event(_app: &App, model: &mut Model, event: Event) {
    match event {
        Event::WindowEvent {
            id: _,
            simple: Some(event),
        } => match event {
            MouseMoved(pos) => model.mouse = pos,
            MousePressed(MouseButton::Left) => model.origin = model.mouse,
            _ => {}
        },
        _ => {}
    };
}

fn view(app: &App, _model: &Model, frame: Frame) {
    let draw = app.draw();
    draw.background().color(DARKSALMON);
    draw_quadtree_node(
        &draw,
        &_model.tree,
        Rect::from_w_h(RENDER_SIZE, RENDER_SIZE),
    );
    let origin = (_model.origin + vec2(RENDER_SIZE, RENDER_SIZE) / 2.0) / RENDER_SIZE;
    let dir = (_model.mouse - _model.origin) / RENDER_SIZE;
    let res = raycast::raycast(
        &_model.tree,
        Ray {
            origin: (origin.x, origin.y),
            direction: (dir.x, dir.y),
        },
    );

    for point in res.points {
        draw.ellipse()
            .radius(5.0)
            .color(GREEN)
            .xy(_model.origin + (_model.mouse - _model.origin) * point);
    }
    if let Some(hit) = res.hit {
        draw.ellipse()
            .radius(5.0)
            .color(RED)
            .xy(_model.origin + (_model.mouse - _model.origin) * hit);
    }

    draw.arrow()
        .start(_model.origin)
        .end(_model.mouse)
        .color(BLACK);
    draw.to_frame(app, &frame).unwrap();
}

fn draw_quadtree_node(draw: &Draw, tree: &QuadTreeNode, parent: Rect) {
    if match tree {
        QuadTreeNode::Empty => true,
        QuadTreeNode::Solid => {
            draw.rect().xy(parent.xy()).wh(parent.wh()).color(PLUM);
            false
        }
        QuadTreeNode::Parent(children) => {
            draw_quadtree_node(
                draw,
                &children[0],
                Rect::from_wh(parent.wh() / 2.0).bottom_left_of(parent),
            );
            draw_quadtree_node(
                draw,
                &children[1],
                Rect::from_wh(parent.wh() / 2.0).top_left_of(parent),
            );
            draw_quadtree_node(
                draw,
                &children[2],
                Rect::from_wh(parent.wh() / 2.0).bottom_right_of(parent),
            );
            draw_quadtree_node(
                draw,
                &children[3],
                Rect::from_wh(parent.wh() / 2.0).top_right_of(parent),
            );
            true
        }
    } {
        draw.rect()
            .xy(parent.xy())
            .wh(parent.wh())
            .no_fill()
            .stroke_opts(StrokeOptions::default())
            .stroke(WHITE);
    }
}
