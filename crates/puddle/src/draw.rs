use freya::engine::prelude::{
    Canvas, Color, Font, FontMgr, FontStyle, Paint, PaintCap, PaintJoin, PaintStyle, PathBuilder,
    Rect, Typeface,
};
use puddle_core::{Ellipse, Figure, Letter, Mode, Outline, Point, Stroke};

const BODY_WIDTH: f32 = 2.5;
const EYE_WIDTH: f32 = 2.0;
const MOUTH_WIDTH: f32 = 1.5;
const SNORE_FONT: &str = "Comic Sans MS";
const SNORE_LETTER: &str = "z";

pub(crate) fn snore_typeface() -> Option<Typeface> {
    let fonts = FontMgr::new();
    fonts
        .match_family_style(SNORE_FONT, FontStyle::normal())
        .or_else(|| fonts.legacy_make_typeface(None, FontStyle::normal()))
}

pub(crate) fn draw(canvas: &Canvas, figure: &Figure, mode: Mode, typeface: Option<&Typeface>) {
    let color = match mode {
        Mode::Rest => Color::BLACK,
        Mode::Explore => Color::from_rgb(0xe0, 0xe0, 0xe0),
    };
    body(canvas, &figure.body, &line(color, BODY_WIDTH));
    for eye in figure.eyes.iter().flatten() {
        stroke(canvas, eye, &line(color, EYE_WIDTH));
    }
    if let Some(mouth) = &figure.mouth {
        ellipse(canvas, mouth, &line(color, MOUTH_WIDTH));
    }
    if let (Some(letters), Some(typeface)) = (&figure.snore, typeface) {
        for letter in letters {
            snore(canvas, letter, typeface, color);
        }
    }
}

fn line(color: Color, width: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint.set_stroke_cap(PaintCap::Round);
    paint.set_stroke_join(PaintJoin::Round);
    paint.set_color(color);
    paint
}

fn body(canvas: &Canvas, outline: &Outline, paint: &Paint) {
    let mut path = PathBuilder::new();
    path.move_to(xy(outline.start));
    for curve in &outline.curves {
        path.cubic_to(xy(curve.control1), xy(curve.control2), xy(curve.end));
    }
    path.close();
    canvas.draw_path(&path.detach(), paint);
}

fn stroke(canvas: &Canvas, stroke: &Stroke, paint: &Paint) {
    let mut path = PathBuilder::new();
    match *stroke {
        Stroke::Line { from, to } => {
            path.move_to(xy(from));
            path.line_to(xy(to));
        }
        Stroke::Arc { from, control, to } => {
            path.move_to(xy(from));
            path.quad_to(xy(control), xy(to));
        }
    }
    canvas.draw_path(&path.detach(), paint);
}

fn ellipse(canvas: &Canvas, ellipse: &Ellipse, paint: &Paint) {
    let (x, y) = xy(ellipse.center);
    let (radius_x, radius_y) = (ellipse.radius_x as f32, ellipse.radius_y as f32);
    canvas.draw_oval(
        Rect::from_ltrb(x - radius_x, y - radius_y, x + radius_x, y + radius_y),
        paint,
    );
}

fn snore(canvas: &Canvas, letter: &Letter, typeface: &Typeface, color: Color) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    let font = Font::from_typeface(typeface, letter.size as f32);
    canvas.draw_str(SNORE_LETTER, xy(letter.origin), &font, &paint);
}

fn xy(point: Point) -> (f32, f32) {
    (point.x as f32, point.y as f32)
}
