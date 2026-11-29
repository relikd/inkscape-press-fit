// version: 2026-11-29
use serde::Deserialize;
use usvg::{Node, Options, Path, Tree};
use usvg::tiny_skia_path::PathSegment;
use usvg::tiny_skia_path::Point as SkiaPt;

type Contour = Vec<Option<f64>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Bounds {
    fn from_rect(rect: usvg::Rect) -> Self {
        Self {
            min_x: rect.left() as f64,
            min_y: rect.top() as f64,
            max_x: rect.right() as f64,
            max_y: rect.bottom() as f64,
        }
    }
}

pub struct PreprocessResult<'a> {
    /// moving objects
    pub mo: Vec<&'a Path>,
    /// obstacle objects
    pub oo: Vec<&'a Path>,
    /// scanline range
    pub range: (f64, f64),
}

pub fn preprocess<'a>(
    tree: &'a Tree,
    selected_ids: &[String],
    direction: Direction,
    padding: f64,
) -> Option<PreprocessResult<'a>> {
    let selected_ids: Vec<&str> = selected_ids.iter().map(String::as_str).collect();
    let mut mo = Vec::new();
    let mut obstacles = Vec::new();

    split_moving_and_obstacles(
        tree.root(), false, &selected_ids, &mut mo, &mut obstacles,
    );

    // let xx: Vec<_> = obstacles.iter().map(|x| x.id()).collect();
    // eprintln!("obstacle ids: {:?}", xx);

    let mut mo_bounds = mo
        .iter()
        .filter_map(|node| node.abs_bounding_box().map(Bounds::from_rect))
        .reduce(|a, b| Bounds {
            min_x: a.min_x.min(b.min_x),
            min_y: a.min_y.min(b.min_y),
            max_x: a.max_x.max(b.max_x),
            max_y: a.max_y.max(b.max_y),
        })?;

    // start / end points of scanline
    let range = match direction {
        Direction::Left | Direction::Right => (mo_bounds.min_y, mo_bounds.max_y),
        Direction::Up | Direction::Down => (mo_bounds.min_x, mo_bounds.max_x),
    };

    // extend bounds to include padding
    let pad = padding.max(0.0);
    match direction {
        Direction::Left | Direction::Right => {
            mo_bounds.min_y -= pad;
            mo_bounds.max_y += pad;
        },
        Direction::Up | Direction::Down => {
            mo_bounds.min_x -= pad;
            mo_bounds.max_x += pad;
        },
    };

    let is_ahead = match direction {
        Direction::Right => is_ahead_right,
        Direction::Left => is_ahead_left,
        Direction::Down => is_ahead_down,
        Direction::Up => is_ahead_up,
    };

    let oo = obstacles
        .into_iter()
        .filter(|node| {
            node.abs_bounding_box()
                .map(Bounds::from_rect)
                .is_some_and(|oo_bounds| is_ahead(mo_bounds, oo_bounds))
        })
        .collect();

    Some(PreprocessResult { mo, oo, range })
}

fn split_moving_and_obstacles<'a>(
    group: &'a usvg::Group,
    inherited_selected: bool,
    selected_ids: &[&str],
    moving_objects: &mut Vec<&'a Path>,
    obstacles: &mut Vec<&'a Path>,
) {
    for node in group.children() {
        let selected = inherited_selected || selected_ids.contains(&node.id());

        match node {
            Node::Path(path) => {
                if path.fill().is_some() || path.stroke().is_some() {
                    if selected {
                        moving_objects.push(path);
                    } else {
                        obstacles.push(path);
                    }
                }
            }
            Node::Group(child_group) => {
                split_moving_and_obstacles(
                    child_group,
                    selected,
                    selected_ids,
                    moving_objects,
                    obstacles,
                );
            }
            Node::Image(_) | Node::Text(_) => {}
        }
    }
}

fn is_ahead_right(mo: Bounds, oo: Bounds) -> bool {
    oo.max_x >= mo.min_x && oo.min_y <= mo.max_y && oo.max_y >= mo.min_y
}

fn is_ahead_left(mo: Bounds, oo: Bounds) -> bool {
    oo.min_x <= mo.max_x && oo.min_y <= mo.max_y && oo.max_y >= mo.min_y
}

fn is_ahead_down(mo: Bounds, oo: Bounds) -> bool {
    oo.max_y >= mo.min_y && oo.min_x <= mo.max_x && oo.max_x >= mo.min_x
}

fn is_ahead_up(mo: Bounds, oo: Bounds) -> bool {
    oo.min_y <= mo.max_y && oo.min_x <= mo.max_x && oo.max_x >= mo.min_x
}

// flattening

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn transformed(self, transform: &usvg::Transform) -> Self {
        let mut point = SkiaPt::from_xy(self.x as f32, self.y as f32);
        transform.map_point(&mut point);

        Self {
            x: point.x as f64,
            y: point.y as f64,
        }
    }
}

type Polyline = Vec<Point>;

pub fn path_polylines(path: &usvg::Path, tolerance: f64) -> Vec<Polyline> {
    let tolerance = if tolerance.is_finite() && tolerance > 0.0 {
        tolerance
    } else {
        0.05
    };

    let transform = path.abs_transform();
    let mut output = Vec::new();
    let mut current_line: Option<Polyline> = None;
    let mut current_point: Option<Point> = None;
    let mut subpath_start: Option<Point> = None;

    for segment in path.data().segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                finish_polyline(&mut current_line, &mut output);

                let p = transform_pt(&transform, p);
                current_line = Some(vec![p]);
                current_point = Some(p);
                subpath_start = Some(p);
            }

            PathSegment::LineTo(p) => {
                let end = transform_pt(&transform, p);
                push_point(&mut current_line, end);
                current_point = Some(end);
            }

            PathSegment::QuadTo(cp, end) => {
                if let Some(start) = current_point {
                    let cp = transform_pt(&transform, cp);
                    let end = transform_pt(&transform, end);

                    flatten_quadratic(
                        start, cp, end, tolerance, 0, &mut current_line,
                    );

                    current_point = Some(end);
                }
            }

            PathSegment::CubicTo(cp1, cp2, end) => {
                if let Some(start) = current_point {
                    let cp1 = transform_pt(&transform, cp1);
                    let cp2 = transform_pt(&transform, cp2);
                    let end = transform_pt(&transform, end);

                    flatten_cubic(
                        start, cp1, cp2, end, tolerance, 0, &mut current_line,
                    );

                    current_point = Some(end);
                }
            }

            PathSegment::Close => {
                if let (Some(start), Some(end)) = (subpath_start, current_point) {
                    if start != end {
                        push_point(&mut current_line, start);
                    }
                    current_point = Some(start);
                }
            }
        }
    }

    finish_polyline(&mut current_line, &mut output);
    output
}

fn transform_pt(transform: &usvg::Transform, pt: SkiaPt) -> Point {
    let mut p = SkiaPt::from_xy(pt.x, pt.y);
    transform.map_point(&mut p);

    Point { x: p.x as f64, y: p.y as f64 }
}

fn push_point(line: &mut Option<Polyline>, point: Point) {
    if let Some(line) = line {
        line.push(point);
    }
}

fn finish_polyline(line: &mut Option<Polyline>, output: &mut Vec<Polyline>) {
    if let Some(line) = line.take() {
        if line.len() >= 2 {
            output.push(line);
        }
    }
}

fn midpoint(a: Point, b: Point) -> Point {
    Point {
        x: (a.x + b.x) * 0.5,
        y: (a.y + b.y) * 0.5,
    }
}

// fn distance_to_line(point: Point, start: Point, end: Point) -> f64 {
//     let dx = end.x - start.x;
//     let dy = end.y - start.y;
//     let length = dx.hypot(dy);

//     if length == 0.0 {
//         return (point.x - start.x).hypot(point.y - start.y);
//     }

//     ((dy * point.x - dx * point.y + end.x * start.y - end.y * start.x).abs())
//         / length
// }

fn distance_to_segment(point: Point, start: Point, end: Point) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length_squared = dx * dx + dy * dy;

    if length_squared == 0.0 {
        return (point.x - start.x).hypot(point.y - start.y);
    }

    let t = (((point.x - start.x) * dx + (point.y - start.y) * dy)
        / length_squared)
        .clamp(0.0, 1.0);

    let closest = Point {
        x: start.x + t * dx,
        y: start.y + t * dy,
    };

    (point.x - closest.x).hypot(point.y - closest.y)
}


fn flatten_quadratic(
    start: Point,
    cp: Point,
    end: Point,
    tolerance: f64,
    depth: u32,
    line: &mut Option<Polyline>,
) {
    if depth >= 16 || distance_to_segment(cp, start, end) <= tolerance {
        push_point(line, end);
        return;
    }

    let start_control = midpoint(start, cp);
    let control_end = midpoint(cp, end);
    let middle = midpoint(start_control, control_end);

    flatten_quadratic(
        start,
        start_control,
        middle,
        tolerance,
        depth + 1,
        line,
    );
    flatten_quadratic(
        middle,
        control_end,
        end,
        tolerance,
        depth + 1,
        line,
    );
}

fn flatten_cubic(
    start: Point,
    cp1: Point,
    cp2: Point,
    end: Point,
    tolerance: f64,
    depth: u32,
    line: &mut Option<Polyline>,
) {
    let flatness = distance_to_segment(cp1, start, end)
        .max(distance_to_segment(cp2, start, end));

    if depth >= 16 || flatness <= tolerance {
        push_point(line, end);
        return;
    }

    let a = midpoint(start, cp1);
    let b = midpoint(cp1, cp2);
    let c = midpoint(cp2, end);
    let d = midpoint(a, b);
    let e = midpoint(b, c);
    let middle = midpoint(d, e);

    flatten_cubic(start, a, d, middle, tolerance, depth + 1, line);
    flatten_cubic(middle, e, c, end, tolerance, depth + 1, line);
}

// scanline

/// return points between with interval (always includes end)
fn discretize(start: f64, end: f64, interval: f64) -> Vec<f64> {
    std::iter::successors(Some(start), move |&current| Some(current + interval))
        .take_while(|&point| point < end)
        .chain(std::iter::once(end))
        .collect()
}

/// interval points incl. original start and end without padding
fn gen_scanlines(start: f64, end: f64, interval: f64, padding: f64) -> Vec<f64> {
    let interval = if interval.is_finite() && interval > 0.0 {
        interval
    } else {
        0.2
    };
    let pad = padding.max(0.0);

    discretize(start - pad, start, interval)
        .into_iter()
        .chain(discretize(start, end, interval).into_iter().skip(1))
        .chain(discretize(end, end + pad, interval).into_iter().skip(1))
        .collect()
}

pub fn contour_values(
    node: &usvg::Path,
    scanlines: &[f64],
    direction: Direction,
    tolerance: f64,
    limits: &[(f64, f64)],
    extremum: fn(f64, f64) -> f64,
) -> Contour {
    match direction {
        Direction::Right | Direction::Left => {
            values_by_scanline(node, scanlines, tolerance, extremum, limits, |y, a, b| {
                if a.y == b.y {
                    (y - a.y).abs().lt(&1e-9).then_some(extremum(a.x, b.x))
                } else if (a.y <= y && y < b.y) || (b.y <= y && y < a.y) {
                    let t = (y - a.y) / (b.y - a.y);
                    Some(a.x + t * (b.x - a.x))
                } else {
                    None
                }
            })
        }
        Direction::Down | Direction::Up => {
            values_by_scanline(node, scanlines, tolerance, extremum, limits, |x, a, b| {
                if a.x == b.x {
                    (x - a.x).abs().lt(&1e-9).then_some(extremum(a.y, b.y))
                } else if (a.x <= x && x < b.x) || (b.x <= x && x < a.x) {
                    let t = (x - a.x) / (b.x - a.x);
                    Some(a.y + t * (b.y - a.y))
                } else {
                    None
                }
            })
        }
    }
}

fn values_by_scanline(
    node: &usvg::Path,
    scanlines: &[f64],
    tolerance: f64,
    extremum: fn(f64, f64) -> f64,
    limits: &[(f64, f64)],
    intersection: impl Fn(f64, Point, Point) -> Option<f64>,
) -> Contour {
    let polylines = path_polylines(node, tolerance);
    return scanlines
        .iter()
        .zip(limits)
        .map(|(&scan, &(low, high))| {
            polylines
                .iter()
                .flat_map(|line| line.windows(2))
                .filter_map(|pt| {
                    intersection(scan, pt[0], pt[1])
                        .and_then(|x| (low <= x && x <= high).then_some(x))
                })
                .reduce(extremum)
        })
        .collect();
}

// contours

#[derive(Debug)]
pub struct ContourResults {
    pub mo: Contour,
    pub oo: Contour,
}

pub fn contours_for_objects(
    result: &PreprocessResult<'_>,
    scanlines: &[f64],
    direction: Direction,
    tolerance: f64,
) -> Option<ContourResults> {
    let (mo_extremum, oo_extremum): (fn(f64, f64) -> f64, fn(f64, f64) -> f64) = match direction {
        Direction::Right | Direction::Down => (f64::max, f64::min),
        Direction::Left | Direction::Up => (f64::min, f64::max),
    };

    // determine front-most scanline for moving object

    let limits: Vec<(f64, f64)> = std::iter::repeat((f64::MIN, f64::MAX)).take(scanlines.len()).collect();

    let multi_mo: Vec<Contour> = result.mo
        .iter()
        .map(|node| contour_values(
            node,
            scanlines,
            direction,
            tolerance,
            &limits,
            mo_extremum,
        ))
        .collect();

    if multi_mo.is_empty() {
        return None;
    }

    let single_mo = consolidate_contours(multi_mo, mo_extremum);

    // front-line for obstacle objects

    let minimum = single_mo.iter().filter_map(|x| *x).reduce(oo_extremum)?;
    let limits = fill_edges_and_gaps(
        &single_mo,
        minimum,
        match direction {
            Direction::Right | Direction::Down => |x| (x, f64::MAX),
            Direction::Left | Direction::Up => |x| (f64::MIN, x),
        });

    let multi_oo: Vec<Contour> = result.oo
        .iter()
        .map(|node| contour_values(
            node,
            scanlines,
            direction,
            tolerance,
            &limits,
            oo_extremum),
        )
        .collect();

    if multi_oo.is_empty() {
        return None;
    }

    let single_oo = consolidate_contours(multi_oo, oo_extremum);

    Some(ContourResults { mo: single_mo, oo: single_oo })
}

pub fn consolidate_contours(
    contours: Vec<Contour>,
    extremum: fn(f64, f64) -> f64,
) -> Contour {
    let Some(first) = contours.first() else {
        return Vec::new();
    };

    let mut combined = vec![None; first.len()];

    for object_contours in contours {
        for (combined_value, object_value) in combined.iter_mut().zip(object_contours) {
            if let Some(value) = object_value {
                *combined_value = Some(match *combined_value {
                    Some(current) => extremum(current, value),
                    None => value,
                });
            }
        }
    }

    combined
}

fn fill_edges_and_gaps<T>(vec: &[Option<f64>], middle: f64, func: fn (f64) -> T) -> Vec<T> {
    let first = vec.iter().position(Option::is_some).unwrap();
    let last = vec.iter().rposition(Option::is_some).unwrap();

    let first_val = vec[first].unwrap();
    let last_val = vec[last].unwrap();

    vec
        .iter()
        .enumerate()
        .map(|(i, val)| match val {
            Some(val) => func(*val),
            None if i < first => func(first_val),
            None if i > last => func(last_val),
            None => func(middle),
        })
        .collect()
}

// minimum gap with padding

pub fn translation_until_padding(
    contours: ContourResults,
    direction: Direction,
    interval: f64,
    padding: f64,
) -> Option<f64> {
    let sign = match direction {
        Direction::Right | Direction::Down => 1.0,
        Direction::Left | Direction::Up => -1.0,
    };

    let padding = padding.max(0.0);
    let mut limit: Option<f64> = None;

    for (i, m) in contours.mo.iter().enumerate() {
        let Some(m) = *m else { continue };

        for (j, o) in contours.oo.iter().enumerate() {
            let Some(o) = *o else { continue };

            let along = sign * (o - m);
            if along <= 0.0 {
                continue;
            }

            let perpendicular = (j as f64 - i as f64) * interval;
            if padding > 0.0 && perpendicular.abs() >= padding {
                continue;
            }

            let t = along - (padding * padding - perpendicular * perpendicular).sqrt();
            if t <= 0.0 { // already intersecting
                return Some(0.0);
            }
            limit = Some(limit.map_or(t, |current| current.min(t)));
        }
    }

    limit
}

// main entry point

pub fn cli(
    svg: String,
    selected_ids: Vec<String>,
    direction: Direction,
    padding: f64,
    interval: f64,
    tolerance: f64,
) -> Option<f64> {
    let tree = Tree::from_str(&svg, &Options::default()).ok()?;
    
    let preprocessed = preprocess(
        &tree,
        &selected_ids,
        direction,
        padding,
    )?;

    let (start, end) = preprocessed.range;
    let scanlines = gen_scanlines(start, end, interval, padding);

    let contours = contours_for_objects(
        &preprocessed,
        &scanlines,
        direction,
        tolerance,
    )?;

    // let mo: Vec<_> = contours.mo.iter().map(|x| x.unwrap_or(-1.0) as i64).collect();
    // let oo: Vec<_> = contours.oo.iter().map(|x| x.unwrap_or(-1.0) as i64).collect();
    // eprintln!("range:");
    // eprintln!("{:?}", preprocessed.range);
    // eprintln!("mo:");
    // eprintln!("{:?}", mo);
    // eprintln!("oo:");
    // eprintln!("{:?}", oo);

    let gap = translation_until_padding(
        contours,
        direction,
        interval,
        padding,
    );

    gap
}
