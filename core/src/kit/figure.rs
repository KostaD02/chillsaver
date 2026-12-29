// * characters and creatures built from simple shapes in figure units, shaded at canvas resolution
use crate::canvas::{Canvas, bands};
use crate::util::{Rgb, noise2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Steel,
    Bronze,
    Crimson,
    Leather,
    Bone,
    Skin,
    Dark,
    Wood,
    Stave,
    Copper,
    Teal,
    Ginger,
    Foam,
    Cream,
    Plum,
    Gold,
    Flame,
    Feather,
    Blue,
    Moss,
}

impl Material {
    // * five tones, shadow to highlight
    fn ramp(self) -> [Rgb; 5] {
        let color = |hexes: [u32; 5]| hexes.map(|hex| Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8));
        color(match self {
            Material::Steel => [0x1c232c, 0x39444f, 0x5f6e78, 0x93a3a8, 0xdbe6e2],
            Material::Bronze => [0x2e2216, 0x5c4424, 0x8d6c36, 0xc29c56, 0xf0d898],
            Material::Crimson => [0x2a0f18, 0x511a24, 0x7e2930, 0xa9433c, 0xcf6a50],
            Material::Leather => [0x20160f, 0x3d2a1b, 0x5f432a, 0x86623e, 0xae8759],
            Material::Bone => [0x3b3226, 0x6f6148, 0xa4946f, 0xcfc29a, 0xf2ead0],
            Material::Skin => [0x5a3026, 0x90543e, 0xc08460, 0xe0a982, 0xf6cda8],
            Material::Dark => [0x08090c, 0x0d0f14, 0x14171d, 0x1c2028, 0x262b34],
            Material::Wood | Material::Stave => [0x2a1a10, 0x4e321d, 0x77502c, 0xa0713f, 0xc79a60],
            Material::Copper => [0x3a170f, 0x73311d, 0xaa5530, 0xda8752, 0xffc894],
            Material::Teal => [0x0c2529, 0x164349, 0x26676a, 0x44918c, 0x7cc0b0],
            Material::Ginger => [0x451a0c, 0x7e3412, 0xb4561c, 0xda812f, 0xf5b05a],
            Material::Foam => [0x8c7f6a, 0xbdb097, 0xe0d6c0, 0xf4eddd, 0xffffff],
            Material::Cream => [0x4d4439, 0x83755d, 0xb5a582, 0xdccda6, 0xf8efd0],
            Material::Plum => [0x1f1228, 0x3a2148, 0x5b376a, 0x83558c, 0xb084b0],
            Material::Gold => [0x4a3010, 0x86601c, 0xc4952e, 0xf0c850, 0xfff0a4],
            Material::Feather => [0x05070c, 0x0c1019, 0x161d2a, 0x2a374c, 0x566a86],
            Material::Blue => [0x101a30, 0x1e3052, 0x304a76, 0x4e6f9c, 0x8cabc8],
            Material::Moss => [0x18241a, 0x2c4028, 0x466038, 0x6a864a, 0x9cb06c],
            Material::Flame => [0xffb040, 0xffcc60, 0xffe08a, 0xfff0b8, 0xffffea],
        })
    }
}

enum Shape {
    Ellipse(f32, f32, f32, f32),
    // * from, to, radius at each end
    Capsule(f32, f32, f32, f32, f32, f32),
    Polygon(Vec<(f32, f32)>),
}

impl Shape {
    // * the box around it: top left, bottom right
    fn bounds(&self) -> ((f32, f32), (f32, f32)) {
        match self {
            Shape::Ellipse(x, y, radius_x, radius_y) => ((x - radius_x, y - radius_y), (x + radius_x, y + radius_y)),
            Shape::Capsule(x0, y0, x1, y1, radius0, radius1) => {
                let radius = radius0.max(*radius1);
                (
                    (x0.min(*x1) - radius, y0.min(*y1) - radius),
                    (x0.max(*x1) + radius, y0.max(*y1) + radius),
                )
            }
            Shape::Polygon(points) => {
                points
                    .iter()
                    .fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(low, high), point| {
                        (
                            (low.0.min(point.0), low.1.min(point.1)),
                            (high.0.max(point.0), high.1.max(point.1)),
                        )
                    })
            }
        }
    }

    // * inside: a rough surface normal, each part in -1..1
    fn hit(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        match self {
            Shape::Ellipse(center_x, center_y, radius_x, radius_y) => {
                let normal = ((x - center_x) / radius_x, (y - center_y) / radius_y);
                (normal.0 * normal.0 + normal.1 * normal.1 <= 1.0).then_some(normal)
            }
            Shape::Capsule(x0, y0, x1, y1, radius0, radius1) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let along = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(0.001)).clamp(0.0, 1.0);
                let radius = radius0 + (radius1 - radius0) * along;
                let normal = ((x - x0 - dx * along) / radius, (y - y0 - dy * along) / radius);
                (normal.0 * normal.0 + normal.1 * normal.1 <= 1.0).then_some(normal)
            }
            Shape::Polygon(points) => {
                let (mut inside, mut j) = (false, points.len() - 1);
                let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
                for i in 0..points.len() {
                    let (point, previous) = (points[i], points[j]);
                    if (point.1 > y) != (previous.1 > y)
                        && x < (previous.0 - point.0) * (y - point.1) / (previous.1 - point.1) + point.0
                    {
                        inside = !inside;
                    }
                    low = (low.0.min(point.0), low.1.min(point.1));
                    high = (high.0.max(point.0), high.1.max(point.1));
                    j = i;
                }
                let normal = |value: f32, from: f32, to: f32| (value * 2.0 - from - to) / (to - from).max(0.1);
                inside.then(|| (normal(x, low.0, high.0) * 0.7, normal(y, low.1, high.1) * 0.45))
            }
        }
    }
}

// * a figure faces right, stands on y = 0 and grows toward negative y
#[derive(Default)]
pub struct Figure {
    parts: Vec<(Shape, Material)>,
    pub lamp: Option<(f32, f32)>,
    // * added to every y, so one torso serves both sitting and standing
    pub hip: f32,
}

impl Figure {
    pub fn ellipse(&mut self, material: Material, x: f32, y: f32, radius_x: f32, radius_y: f32) {
        self.parts
            .push((Shape::Ellipse(x, y + self.hip, radius_x, radius_y), material));
    }
    pub fn capsule(&mut self, material: Material, from: (f32, f32), to: (f32, f32), radius0: f32, radius1: f32) {
        self.parts.push((
            Shape::Capsule(from.0, from.1 + self.hip, to.0, to.1 + self.hip, radius0, radius1),
            material,
        ));
    }
    pub fn polygon(&mut self, material: Material, points: &[(f32, f32)]) {
        let points = points.iter().map(|&(x, y)| (x, y + self.hip)).collect();
        self.parts.push((Shape::Polygon(points), material));
    }
    // * thigh, shin, knee and boot; `far` legs sit a little behind
    pub fn leg(&mut self, material: Material, knee: Material, sit: bool, far: bool, radius: f32) {
        let offset = if far { 2.6 } else { 0.0 };
        let (hip, joint, foot) = if sit {
            (
                (offset, -8.0 - offset * 0.5),
                (10.0 + offset, -10.5 - offset * 0.4),
                (10.0 + offset * 1.6, -2.4),
            )
        } else {
            (
                (offset * 1.3 - 2.0, -19.0),
                (offset * 1.9 - 2.2, -10.5),
                (offset * 2.1 - 2.6, -2.4),
            )
        };
        self.capsule(material, hip, joint, radius * 1.15, radius * 0.95);
        self.capsule(material, joint, foot, radius * 0.9, radius * 0.7);
        self.ellipse(Material::Leather, foot.0 + 1.5, -1.5, 3.7, 1.7);
        self.ellipse(knee, joint.0 + 0.4, joint.1, radius * 0.95, radius * 0.95);
    }
    pub fn seat(&mut self) {
        self.capsule(Material::Wood, (-10.0, -3.9), (5.0, -3.9), 3.9, 3.9);
        self.ellipse(Material::Bone, 6.0, -3.9, 2.2, 3.5);
        self.ellipse(Material::Wood, 6.0, -3.9, 1.2, 2.0);
    }
}

#[derive(Default)]
pub struct Drawn {
    // * every lit pixel with its true color, so firelight can bring it back at night
    pub body: Vec<(i32, i32, Rgb)>,
    pub rim: Vec<(i32, i32)>,
    pub lamp: Option<(f32, f32)>,
}

// * `scale` is pixels per figure unit; `rim` is the side facing the fire (-1 left, 1 right)
#[allow(clippy::too_many_arguments)]
pub fn draw(canvas: &mut Canvas, figure: &Figure, center_x: f32, base: f32, scale: f32, flip: bool, rim: i32) -> Drawn {
    let side = if flip { -1.0 } else { 1.0 };
    let (half_width, up) = ((24.0 * scale).ceil() as i32, (60.0 * scale).ceil() as i32);
    let (width, height) = (half_width * 2 + 1, up + 3);
    let unit = |grid_x: i32, grid_y: i32| {
        (
            (grid_x - half_width) as f32 * side / scale,
            (grid_y - up) as f32 / scale,
        )
    };
    // the box each part covers: columns, then rows
    let boxes: Vec<_> = figure
        .parts
        .iter()
        .map(|(shape, _)| {
            let (low, high) = shape.bounds();
            let (left, right) = if flip { (-high.0, -low.0) } else { (low.0, high.0) };
            let columns =
                ((left * scale) as i32 + half_width - 1).max(0)..((right * scale) as i32 + half_width + 2).min(width);
            let rows = ((low.1 * scale) as i32 + up - 1).max(0)..((high.1 * scale) as i32 + up + 2).min(height);
            (columns, rows)
        })
        .collect();
    // the grid is only as big as the parts need
    let seen = || {
        boxes
            .iter()
            .filter(|(columns, rows)| !columns.is_empty() && !rows.is_empty())
    };
    let (x0, y0) = seen().fold((width, height), |corner, (columns, rows)| {
        (corner.0.min(columns.start), corner.1.min(rows.start))
    });
    let (x1, y1) = seen().fold((x0, y0), |corner, (columns, rows)| {
        (corner.0.max(columns.end), corner.1.max(rows.end))
    });
    let wide = x1 - x0;
    let mut grid: Vec<(usize, (f32, f32))> = vec![(0, (0.0, 0.0)); (wide * (y1 - y0)) as usize];
    // later parts lie on top; each visits only its own box
    for (i, ((shape, _), (columns, rows))) in figure.parts.iter().zip(&boxes).enumerate() {
        for grid_y in rows.clone() {
            for grid_x in columns.clone() {
                let (ux, uy) = unit(grid_x, grid_y);
                if let Some(normal) = shape.hit(ux, uy) {
                    grid[((grid_y - y0) * wide + grid_x - x0) as usize] = (i + 1, normal);
                }
            }
        }
    }
    let part_at = |x: i32, y: i32| {
        if x < x0 || y < y0 || x >= x1 || y >= y1 {
            0
        } else {
            grid[((y - y0) * wide + x - x0) as usize].0
        }
    };
    let mut out = Drawn {
        lamp: figure
            .lamp
            .map(|(x, y)| (center_x + x * side * scale, base + y * scale)),
        ..Drawn::default()
    };
    let ramps: Vec<[Rgb; 5]> = figure.parts.iter().map(|(_, material)| material.ramp()).collect();
    for grid_y in y0..y1 {
        for grid_x in x0..x1 {
            let (part, normal) = grid[((grid_y - y0) * wide + grid_x - x0) as usize];
            if part == 0 {
                continue;
            }
            let material = figure.parts[part - 1].1;
            let (ux, uy) = unit(grid_x, grid_y);
            let (pixel_x, pixel_y) = (center_x as i32 + grid_x - half_width, base as i32 + grid_y - up);
            let facing = normal.0 * side * -0.34 + normal.1 * -0.86;
            let mut light = 0.5 + 0.44 * facing;
            let mut ramp = ramps[part - 1];
            match material {
                Material::Crimson
                | Material::Cream
                | Material::Plum
                | Material::Teal
                | Material::Blue
                | Material::Moss => {
                    light += 0.13 * (ux * 1.25 + (uy * 0.22).sin() * 1.6).sin();
                }
                Material::Steel | Material::Bronze | Material::Copper => light = 0.48 + (light - 0.5) * 1.3,
                Material::Wood | Material::Leather | Material::Ginger => {
                    light += (noise2(ux * 0.7, uy * 1.8, 19) - 0.5) * 0.4
                }
                Material::Stave => {
                    // hoops bulge with the barrel; staves run between them
                    let sag = normal.1 - 0.16 * (1.0 - normal.0 * normal.0);
                    if [-0.62, 0.0, 0.6].iter().any(|hoop| (sag - hoop).abs() < 0.085) {
                        ramp = Material::Copper.ramp();
                        light = 0.5 + (light - 0.5) * 1.3;
                    } else {
                        let stave = normal.0.clamp(-0.99, 0.99).asin() * 3.4;
                        if (stave - stave.floor()) * scale < 0.34 * scale.max(1.0) {
                            light -= 0.22;
                        }
                        light += (noise2(ux * 1.4, uy * 0.35, 23) - 0.5) * 0.25;
                    }
                }
                _ => {}
            }
            let mut tone = (bands(light, 4.0, pixel_x, pixel_y, 0.16) * 4.0).round() as usize;
            let around = [
                part_at(grid_x - 1, grid_y),
                part_at(grid_x + 1, grid_y),
                part_at(grid_x, grid_y - 1),
                part_at(grid_x, grid_y + 1),
            ];
            let mut color = ramp[tone.min(4)];
            if material != Material::Flame && scale >= 0.8 {
                if around.contains(&0) {
                    color = ramp[0].scale(0.7);
                } else if around.iter().any(|&other| other > part) {
                    // a part on top casts a thin shadow
                    tone = tone.saturating_sub(2);
                    color = ramp[tone];
                }
            }
            canvas.set(pixel_x, pixel_y, color);
            if material != Material::Flame {
                out.body.push((pixel_x, pixel_y, color));
            }
            if rim != 0
                && (part_at(grid_x + rim, grid_y) == 0 || (scale >= 1.6 && part_at(grid_x + rim * 2, grid_y) == 0))
            {
                out.rim.push((pixel_x, pixel_y));
            }
        }
    }
    out
}
