// * where everything in the forest stands: rows are shares of the height (0 top, 1 bottom), offsets are units

// * the row where the forest floor ends, at the feet of the farthest trees
pub const FLOOR: f32 = 0.56;

// * the stream, from the wood to the bottom of the picture: the row, and units right of the middle
pub const BROOK: [(f32, f32); 6] = [
    (0.56, 27.0),
    (0.64, 16.0),
    (0.71, -1.0),
    (0.80, -15.0),
    (0.90, -9.0),
    (1.00, 7.0),
];
// * half the stream's width in units: where it is first seen, and at the bottom of the picture
pub const WIDTH: (f32, f32) = (0.6, 27.0);
// * the rows between which the stream falls over a ledge of rock
pub const FALL: (f32, f32) = (0.702, 0.735);

// * the two great trees: across (share of the width), row of the foot, half the trunk's width and the
// * lean of the top by the upper edge, both in units
pub const GREAT: [(f32, f32, f32, f32); 2] = [(0.105, 0.975, 15.0, 9.0), (0.905, 0.955, 18.0, -13.0)];
// * the owl's bough on the right-hand tree: the row where it leaves the trunk, its reach in units, and how
// * far along it the owl sits
pub const BOUGH: (f32, f32, f32) = (0.305, 64.0, 0.6);

// * the nearer trees of the glade: units right of the middle, row of the foot, half the trunk's width in units
pub const STAND: [(f32, f32, f32); 6] = [
    (-64.0, 0.700, 6.2),
    (-30.0, 0.632, 3.4),
    (-104.0, 0.640, 3.8),
    (84.0, 0.660, 5.2),
    (106.0, 0.618, 3.2),
    (58.0, 0.610, 2.6),
];
// * where the glade lies open between the far trees: units right of the middle, and half its width
pub const GLADE: (f32, f32) = (22.0, 36.0);

// * the fallen log across the stream, each end: units right of the middle, row of the ground, radius in units
pub const LOG: [(f32, f32, f32); 2] = [(-80.0, 0.850, 5.4), (34.0, 0.802, 3.8)];
// * the stone lantern on the right bank: units right of the middle, and the row of its foot
pub const LANTERN: (f32, f32) = (61.0, 0.855);
// * where the deer grazes
pub const DEER: (f32, f32) = (40.0, 0.672);
// * the ring of red mushrooms: its middle, and its two radii in units
pub const RING: ((f32, f32), (f32, f32)) = ((-82.0, 0.935), (17.0, 4.8));
// * patches of bluebells: units right of the middle, row, and how wide the patch is in units
pub const BLUEBELLS: [(f32, f32, f32); 5] = [
    (-112.0, 0.74, 20.0),
    (-44.0, 0.70, 13.0),
    (104.0, 0.75, 22.0),
    (98.0, 0.94, 26.0),
    (-20.0, 0.955, 14.0),
];
