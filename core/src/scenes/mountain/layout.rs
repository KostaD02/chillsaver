// * where each piece of the mountain stands: rows and places across are 0-1 shares of the picture, the rest is in units

// * the row where the sky ends
pub const HORIZON: f32 = 0.55;

// * the sea of clouds: the row of its far edge, and the row of its nearest rank
pub const SEA: (f32, f32) = (0.535, 0.845);

// * the summits, back to front: across, units above the horizon, left and right steepness; the last is the great peak
pub const SUMMITS: [(f32, f32, f32, f32); 5] = [
    (0.115, 50.0, 0.70, 0.86),
    (0.985, 44.0, 0.76, 0.70),
    (0.800, 63.0, 0.86, 0.72),
    (0.555, 60.0, 1.05, 0.74),
    (0.385, 90.0, 0.96, 0.84),
];

// * the ridge that stands out of the clouds on the right, left to right: across, row of its crest
pub const RIDGE: [(f32, f32); 6] = [
    (0.50, 0.700),
    (0.60, 0.640),
    (0.71, 0.610),
    (0.83, 0.548),
    (0.93, 0.505),
    (1.00, 0.520),
];
// * a lone crag that breaks through them on the left: across, row of its top
pub const CRAG: (f32, f32) = (0.235, 0.595);

// * the rim of the ledge the camp is on, left to right: across, row
pub const LEDGE: [(f32, f32); 7] = [
    (0.00, 0.772),
    (0.22, 0.800),
    (0.44, 0.840),
    (0.60, 0.815),
    (0.76, 0.722),
    (0.90, 0.676),
    (1.00, 0.702),
];
// * where the knoll takes over from the turf, across: from, to
pub const KNOLL: (f32, f32) = (0.655, 0.745);

// * what stands on the ledge: across, and how many units below its rim
pub const TENT: (f32, f32) = (0.185, 13.0);
pub const SEAT: (f32, f32) = (0.415, 11.5);
pub const CAIRN: (f32, f32) = (0.615, 6.0);
pub const POLE: (f32, f32) = (0.815, 3.0);
pub const IBEX: (f32, f32) = (0.915, 2.2);
// * the lantern stands this many units left of the seat
pub const LANTERN: f32 = 13.0;
// * the peg of the short string of flags is this many units left of the cairn
pub const PEG: f32 = 30.0;

// * the eagle circles this point in the sky
pub const EAGLE: (f32, f32) = (0.66, 0.25);
