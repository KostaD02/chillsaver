// * where everything in the old town stands: shares of the picture (0-1) across and down, offsets in units

// * the far waterline: the town stands on this row and the river mirrors it
pub const SHORE: f32 = 0.575;
// * how high the far quay and its street stand out of the water, in units
pub const WALL: f32 = 8.0;
// * the middle of the clock tower, across
pub const TOWER: f32 = 0.37;
// * where the bridge leaves the far bank, across
pub const BRIDGE: f32 = 0.675;
// * the bridge, in units: roadway height at the bank, extra height mid-river, distance between arches
pub const DECK: f32 = 16.0;
pub const HUMP: f32 = 6.0;
pub const SPAN: f32 = 33.0;
// * half the width of an arch, in units
pub const ARCH: f32 = 13.0;
// * the middle of the castle hill behind the bridge, across
pub const CASTLE: f32 = 0.86;

// * the edge of the near quay: its row, and the most units of paving a tall picture shows
pub const QUAY: f32 = 0.83;
pub const DEEP: f32 = 31.0;
// * the basin where the boat lies: how far across it reaches from the left, and units the quay steps back
pub const BASIN: (f32, f32) = (0.35, 8.0);
// * the boat in the basin, across
pub const BERTH: f32 = 0.17;
// * the lamp post on the near quay: across, and units behind the edge
pub const LAMP: (f32, f32) = (0.74, 9.0);
// * the visitor stands this many units to the left of the lamp post
pub const VISITOR: f32 = 24.0;
// * the crates on the quay: across, and units behind the edge
pub const STACK: (f32, f32) = (0.445, 12.0);
// * the stretch of river the swans keep to: from, to across, and how far over from the town, 0-1
pub const SWANS: (f32, f32, f32) = (0.36, 0.96, 0.4);
