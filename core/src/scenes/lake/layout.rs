// * where each piece of the lake stands: rows and places across are 0-1 shares of the picture, the rest is in units

// * the far waterline: the sky and the far shore are mirrored about this row
pub const SHORE: f32 = 0.43;

// * the waterline of the spit on the left; the cabin, its pines and the pier are mirrored about this row
pub const POINT: f32 = 0.585;
// * how far the spit stands out of the water, in units
pub const RISE: f32 = 5.5;
// * the middle of the cabin, across
pub const CABIN: f32 = 0.165;
// * where the spit ends, in units to the right of the cabin
pub const TIP: f32 = 66.0;
// * the pines on the spit: units to the right of the cabin, and how tall
pub const PINES: [(f32, f32); 5] = [(-43.0, 86.0), (-30.0, 60.0), (32.0, 72.0), (44.0, 44.0), (58.0, 27.0)];
// * the pier: its start and end in units to the right of the cabin, and the height of its deck over the water
pub const PIER: (f32, f32, f32) = (46.0, 112.0, 4.2);
// * where the boat is tied up, in units to the right of the cabin
pub const MOORING: f32 = 137.0;
// * where it drifts when rowed out: across, row
pub const ADRIFT: (f32, f32) = (0.60, 0.705);

// * the edge of the near bank, left to right: across, row
pub const BANK: [(f32, f32); 6] = [
    (0.00, 0.815),
    (0.16, 0.838),
    (0.38, 0.888),
    (0.50, 0.868),
    (0.64, 0.806),
    (1.00, 0.790),
];
// * the campfire on the bank: across, row
pub const CAMPFIRE: (f32, f32) = (0.655, 0.900);
// * the tent behind it: units to the right of the fire, and units up from it
pub const TENT: (f32, f32) = (44.0, 9.0);
// * the log by the fire: units to the right of the fire, and units down from it
pub const LOG: (f32, f32) = (-47.0, 5.0);
// * the heron in the shallows, across
pub const HERON: f32 = 0.225;
// * the stretch of water the ducks keep to: from, to across, and the row
pub const DUCKS: (f32, f32, f32) = (0.30, 0.90, 0.672);
// * where water lilies lie, across: from, to
pub const LILIES: (f32, f32) = (0.27, 0.62);
// * stretches of the bank where reeds stand: from, to across, and how thick, 0-1
pub const REEDS: [(f32, f32, f32); 4] = [
    (0.00, 0.19, 1.0),
    (0.26, 0.36, 0.8),
    (0.42, 0.53, 0.7),
    (0.95, 1.00, 0.9),
];
