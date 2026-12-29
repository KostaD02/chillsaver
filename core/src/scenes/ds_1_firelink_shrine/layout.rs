// * where every piece of the shrine stands, as shares of the picture: 0 is the left or top edge, 1 the right or bottom

// * the row where the meadow begins
pub const GROUND: f32 = 0.545;

// * the bonfire
pub const BONFIRE: (f32, f32) = (0.335, 0.790);

// * the big tree in the near left corner: the foot of its trunk, below the frame
pub const OAK: (f32, f32) = (-0.01, 1.02);
// * the dead tree behind the ruins, and the limb the crow sits on
pub const SNAG: (f32, f32) = (0.455, 0.600);
pub const PERCH: (f32, f32) = (0.392, 0.258);
// * the far cathedral: its center across
pub const SPIRE: f32 = 0.556;
// * the well: the middle of its foot
pub const WELL: (f32, f32) = (0.766, 0.676);

// * the top of the ruins, left to right: where a stretch begins, its top, how ragged it is.
// * A top at or below the ground leaves a gap; that is how the wall ends at either edge
pub const CREST: [(f32, f32, f32); 10] = [
    (0.000, 1.000, 0.000),
    (0.148, 0.448, 0.013),
    (0.330, 0.388, 0.020),
    (0.370, 0.310, 0.026),
    (0.476, 0.280, 0.020),
    (0.560, 0.316, 0.015),
    (0.646, 0.358, 0.018),
    (0.690, 0.292, 0.014),
    (0.772, 0.366, 0.017),
    (0.952, 0.388, 0.013),
];

// * openings in the ruins: center across, top, half width, foot.
// * half widths are shares of the HEIGHT, so an arch keeps its shape in any window
pub const HOLES: [(f32, f32, f32, f32); 5] = [
    (0.212, 0.482, 0.029, 0.552),
    (0.396, 0.388, 0.013, 0.444),
    (0.428, 0.316, 0.018, 0.400),
    (0.588, 0.384, 0.052, 0.500),
    (0.886, 0.422, 0.034, 0.552),
];
// * indexes into HOLES
pub const CANDLE: usize = 1;
pub const WATCH: usize = 3;
pub const DOOR: usize = 4;

// * the buttresses along the wall
pub const PIERS: [f32; 8] = [0.330, 0.370, 0.476, 0.558, 0.648, 0.770, 0.858, 0.944];

// * the blind arch, a recess filled with ivy: center across, top, half width, foot
pub const BLIND: (f32, f32, f32, f32) = (0.442, 0.458, 0.050, 0.552);

// * the low ledge in the meadow that the crestfallen one sits on: left, right, top
pub const LEDGE: (f32, f32, f32) = (0.300, 0.470, 0.590);

// * the rings of stone round the fire: half width and half height, in pixels at 180 rows
pub const RINGS: [(f32, f32); 3] = [(58.0, 20.0), (82.0, 31.0), (108.0, 43.0)];

// * the three places at the fire, in figure units from its center: to the right, toward the viewer
pub const SEATS: [(f32, f32); 3] = [(37.0, 5.0), (-39.0, 7.0), (-27.0, -15.0)];

// * how much bigger the people are than perspective alone makes them; the serpent and the crow keep their size
pub const PEOPLE_SIZE: f32 = 1.45;

// * where the one on the ledge sits
pub const CRESTFALLEN: f32 = 0.372;
// * where the cliff takes over the right edge
pub const CLIFF: f32 = 0.770;

// * the giant tree on the horizon. Its trunk: middle across at the foot, half width there (a share of the HEIGHT).
// * A bough is a curve (from, bend, to) and its thickness at the start
pub const TRUNK_AT: (f32, f32) = (0.935, 0.200);
pub type Bough = ((f32, f32), (f32, f32), (f32, f32), f32);
pub const ELDER: [Bough; 4] = [
    ((0.965, 0.300), (0.750, 0.000), (0.445, 0.095), 10.0),
    ((0.970, 0.430), (0.780, 0.270), (0.600, 0.215), 9.0),
    ((0.960, 0.180), (0.820, -0.040), (0.590, 0.012), 8.0),
    ((0.955, 0.520), (0.880, 0.360), (0.770, 0.340), 7.0),
];
