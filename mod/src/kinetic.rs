//! Minimal kinetic network: shaft, cogwheel, large cogwheel and creative motor.
//!
//! Each ticking block entity derives its own speed from the block states around it:
//! motors generate 16 RPM, shafts and cogwheels transmit it coaxially, and cogwheels
//! mesh with their neighbours. A later milestone can move this to a cached network.

use std::collections::{HashMap, VecDeque};
use std::sync::RwLock;

use mod_api::{
    BlockEntityEvent, BlockEntityPart, BlockEntitySubmitEvent, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockPart, BlockState,
    ClientHost, Compound, Direction, Host, Identifier, LevelHost, LevelRef, LevelSide, ModelRef,
    Registrar, ServerHost, StandaloneModelsEvent, StateForPlacementEvent, Tag,
};

const SPEED_KEY: &str = "Speed";
const MOTOR_RPM: f32 = 16.0;
const MAX_COMPONENT_NODES: usize = 512;
const SHAFT_HALF_MODEL: &str = "create:block/shaft_half";
const CENTRE: [f32; 3] = [0.5; 3];

static SHAFT_HALF: RwLock<Option<ModelRef>> = RwLock::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Shaft,
    Cogwheel,
    LargeCogwheel,
    Motor,
}

impl Kind {
    fn of(id: &str) -> Option<Self> {
        match id {
            "create:shaft" => Some(Self::Shaft),
            "create:cogwheel" => Some(Self::Cogwheel),
            "create:large_cogwheel" => Some(Self::LargeCogwheel),
            "create:creative_motor" => Some(Self::Motor),
            _ => None,
        }
    }

    fn is_cog(self) -> bool {
        matches!(self, Self::Cogwheel | Self::LargeCogwheel)
    }
}

#[derive(Clone, Copy, Debug)]
struct Node {
    kind: Kind,
    axis: usize,
    facing: Direction,
}

impl Node {
    fn has_shaft_towards(self, face: Direction) -> bool {
        match self.kind {
            Kind::Motor => face == self.facing,
            _ => face_axis(face) == self.axis,
        }
    }
}

fn axis_index(name: &str) -> Option<usize> {
    match name {
        "x" => Some(0),
        "y" => Some(1),
        "z" => Some(2),
        _ => None,
    }
}

fn axis_name(axis: usize) -> &'static str {
    match axis {
        0 => "x",
        1 => "y",
        _ => "z",
    }
}

fn axis_unit(axis: usize) -> [f32; 3] {
    match axis {
        0 => [1.0, 0.0, 0.0],
        1 => [0.0, 1.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    }
}

fn face_axis(face: Direction) -> usize {
    match face {
        Direction::East | Direction::West => 0,
        Direction::Up | Direction::Down => 1,
        Direction::North | Direction::South => 2,
    }
}

fn face_name(face: Direction) -> &'static str {
    match face {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn property<'a>(properties: &'a str, key: &str) -> Option<&'a str> {
    properties.split(',').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        (name == key).then_some(value)
    })
}

fn parse_node(text: &str) -> Option<Node> {
    let (id, properties) = match text.split_once('[') {
        Some((id, rest)) => (id, rest.strip_suffix(']')?),
        None => (text, ""),
    };
    let kind = Kind::of(id)?;
    match kind {
        Kind::Motor => {
            let name = property(properties, "facing")?;
            let facing = Direction::ALL
                .into_iter()
                .find(|direction| face_name(*direction) == name)?;
            Some(Node {
                kind,
                axis: face_axis(facing),
                facing,
            })
        }
        _ => Some(Node {
            kind,
            axis: axis_index(property(properties, "axis")?)?,
            facing: Direction::South,
        }),
    }
}

fn node_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Node> {
    let state = level.block_state(host, pos)?;
    let text = host.block_state_string(state)?;
    parse_node(&text)
}

fn motor_speed(facing: Direction) -> f32 {
    match facing {
        Direction::East | Direction::Up | Direction::South => MOTOR_RPM,
        _ => -MOTOR_RPM,
    }
}

fn is_large_to_small_diff(axis: usize, diff: [i32; 3]) -> bool {
    if diff[axis] != 0 {
        return false;
    }
    (0..3)
        .filter(|other| *other != axis)
        .all(|other| diff[other].abs() == 1)
}

/// Rotation speed factor from one block to another, as RotationPropagator does.
fn modifier(from: Node, to: Node, diff: [i32; 3]) -> Option<f32> {
    let manhattan: i32 = diff.iter().map(|value| value.abs()).sum();
    if manhattan == 1 {
        let direction = Direction::ALL
            .into_iter()
            .find(|direction| direction.normal() == diff)?;
        if from.has_shaft_towards(direction) && to.has_shaft_towards(direction.opposite()) {
            return Some(1.0);
        }
    }

    // Large gears with perpendicular axes mesh across the diagonal.
    if from.kind == Kind::LargeCogwheel
        && to.kind == Kind::LargeCogwheel
        && from.axis != to.axis
    {
        let valid = (0..3).all(|axis| {
            let value = diff[axis];
            if axis == from.axis || axis == to.axis {
                value != 0 && value.abs() == 1
            } else {
                value == 0
            }
        });
        if valid {
            let source_diff = diff[from.axis];
            let target_diff = diff[to.axis];
            return Some(if (source_diff > 0) != (target_diff > 0) {
                -1.0
            } else {
                1.0
            });
        }
    }

    // Large <-> small gear, diagonal in the plane perpendicular to their axis.
    if from.kind == Kind::LargeCogwheel
        && to.kind == Kind::Cogwheel
        && from.axis == to.axis
        && is_large_to_small_diff(from.axis, diff)
    {
        return Some(-2.0);
    }
    if from.kind == Kind::Cogwheel
        && to.kind == Kind::LargeCogwheel
        && from.axis == to.axis
        && is_large_to_small_diff(to.axis, diff)
    {
        return Some(-0.5);
    }

    // Small gears mesh when directly adjacent in their plane.
    if from.kind == Kind::Cogwheel && to.kind == Kind::Cogwheel && manhattan == 1 {
        let direction = Direction::ALL
            .into_iter()
            .find(|direction| direction.normal() == diff)?;
        if face_axis(direction) != from.axis && from.axis == to.axis {
            return Some(-1.0);
        }
    }

    None
}

fn neighbours(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    from: Node,
) -> Vec<([i32; 3], f32)> {
    let mut out = Vec::new();
    for direction in Direction::ALL {
        let diff = direction.normal();
        let next = add(pos, diff);
        if let Some(to) = node_at(host, level, next)
            && let Some(factor) = modifier(from, to, diff)
        {
            out.push((next, factor));
        }
    }
    if from.kind.is_cog() {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let nonzero = [dx, dy, dz].iter().filter(|value| **value != 0).count();
                    if nonzero != 2 {
                        continue;
                    }
                    let diff = [dx, dy, dz];
                    let next = add(pos, diff);
                    if let Some(to) = node_at(host, level, next)
                        && let Some(factor) = modifier(from, to, diff)
                    {
                        out.push((next, factor));
                    }
                }
            }
        }
    }
    out
}

/// Solve the connected kinetic component containing `origin`.
fn solve_speed(host: &dyn Host, origin: [i32; 3]) -> f32 {
    let Some(level) = host.level(host.dimension()) else {
        return 0.0;
    };
    if node_at(host, level, origin).is_none() {
        return 0.0;
    }

    // rel[pos] is speed(pos) / speed(origin).
    let mut rel: HashMap<[i32; 3], f32> = HashMap::new();
    rel.insert(origin, 1.0);
    let mut queue = VecDeque::from([origin]);
    let mut implied_origin: Option<f32> = None;
    let mut conflict = false;

    while let Some(pos) = queue.pop_front() {
        if rel.len() > MAX_COMPONENT_NODES {
            conflict = true;
            break;
        }
        let Some(node) = node_at(host, level, pos) else {
            continue;
        };
        let ratio = rel[&pos];
        if node.kind == Kind::Motor {
            let speed = motor_speed(node.facing) / ratio;
            if let Some(previous) = implied_origin {
                if (previous - speed).abs() > 0.001 {
                    conflict = true;
                }
            } else {
                implied_origin = Some(speed);
            }
        }
        for (next, factor) in neighbours(host, level, pos, node) {
            let expected = ratio * factor;
            if let Some(known) = rel.get(&next) {
                if (known - expected).abs() > 0.001 {
                    conflict = true;
                }
                continue;
            }
            rel.insert(next, expected);
            queue.push_back(next);
        }
    }

    if conflict {
        0.0
    } else {
        implied_origin.unwrap_or(0.0)
    }
}

fn speed_of(nbt: &Compound) -> f32 {
    match nbt.get(&SPEED_KEY.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => 0.0,
    }
}

fn set_speed(nbt: &mut Compound, speed: f32) {
    nbt.insert(SPEED_KEY.into(), Tag::Float(speed.to_bits()));
}

fn rotation_phase(pos: [i32; 3], axis: usize, large: bool) -> f32 {
    let sum: i32 = (0..3)
        .filter(|other| *other != axis)
        .map(|other| pos[other])
        .sum();
    if sum % 2 == 0 {
        22.5
    } else if large {
        11.25
    } else {
        0.0
    }
}

fn looking(yaw: f32, pitch: f32) -> Direction {
    let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
    let look = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    let mut best = Direction::North;
    let mut best_dot = f32::NEG_INFINITY;
    for direction in Direction::ALL {
        let normal = direction.normal();
        let dot = look[0] * normal[0] as f32
            + look[1] * normal[1] as f32
            + look[2] * normal[2] as f32;
        if dot > best_dot {
            best_dot = dot;
            best = direction;
        }
    }
    best
}

fn face_south(draw: &mut dyn mod_api::BlockEntityDrawContext, face: Direction) {
    match face {
        Direction::South => {}
        Direction::East => draw.rotate_about([0.0, 1.0, 0.0], 90.0, CENTRE),
        Direction::West => draw.rotate_about([0.0, 1.0, 0.0], -90.0, CENTRE),
        Direction::North => draw.rotate_about([0.0, 1.0, 0.0], 180.0, CENTRE),
        Direction::Up => draw.rotate_about([1.0, 0.0, 0.0], -90.0, CENTRE),
        Direction::Down => draw.rotate_about([1.0, 0.0, 0.0], 90.0, CENTRE),
    }
}

fn draw_entity(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let Some(kind) = Kind::of(event.block) else {
        return;
    };
    let Some(text) = host.block_state_string(event.state) else {
        return;
    };
    let Some(node) = parse_node(&text) else {
        return;
    };
    let speed = speed_of(&event.entity.nbt);
    let turn = speed * 0.3;
    let draw = &mut *event.draw;

    match kind {
        Kind::Shaft | Kind::Cogwheel | Kind::LargeCogwheel => {
            let Some(key) = host.block_state_id(event.block).map(|state| state.block()) else {
                return;
            };
            draw.spin(
                axis_unit(node.axis),
                CENTRE,
                turn,
                rotation_phase(event.pos, node.axis, kind == Kind::LargeCogwheel),
            );
            let _ = draw.block(key, &[("axis", axis_name(node.axis))]);
        }
        Kind::Motor => {
            let Some(key) = host
                .block_state_id("create:creative_motor")
                .map(|state| state.block())
            else {
                return;
            };
            let _ = draw.block(key, &[("facing", face_name(node.facing))]);
            draw.spin(
                axis_unit(node.axis),
                CENTRE,
                turn,
                rotation_phase(event.pos, node.axis, false),
            );
            draw.push();
            face_south(draw, node.facing);
            if let Some(model) = *SHAFT_HALF
                .read()
                .unwrap_or_else(|poison| poison.into_inner())
            {
                let _ = draw.model(model, 0xFFFF_FFFF);
            }
            draw.pop();
        }
    }
    draw.still();
    draw.keep();
}

struct KineticBlock {
    kind: Kind,
}

#[mod_api::horizon_part]
impl BlockPart for KineticBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = event.context;
        let (key, value) = match self.kind {
            Kind::Motor => {
                let look = looking(context.yaw, context.pitch);
                let facing = if context.sneaking {
                    look
                } else {
                    look.opposite()
                };
                ("facing", face_name(facing))
            }
            _ => ("axis", axis_name(face_axis(context.face))),
        };
        level.state_with_property(event.state, key, value).map(Some)
    }
}

struct KineticEntity;

#[mod_api::horizon_part]
impl BlockPart for KineticEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for KineticEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::new();
        set_speed(&mut nbt, 0.0);
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let previous = speed_of(&event.entity.nbt);
        let speed = solve_speed(&*host, event.pos);
        if (speed - previous).abs() < 0.001 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        set_speed(&mut event.entity.nbt, speed);
        host.block_entity_sync(event.pos);
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = Compound::new();
        set_speed(&mut tag, speed_of(&event.entity.nbt));
        Some(tag)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        draw_entity(host, event);
    }
}

const BLOCKS: [(&str, Kind); 4] = [
    ("create:shaft", Kind::Shaft),
    ("create:cogwheel", Kind::Cogwheel),
    ("create:large_cogwheel", Kind::LargeCogwheel),
    ("create:creative_motor", Kind::Motor),
];

pub fn register(r: &mut dyn Registrar) {
    for (id, kind) in BLOCKS {
        let block = r.block_key(id);
        r.block_part(block, KineticBlock { kind });
    }

    let simple = r
        .block_entity_type("create:simple_kinetic")
        .blocks(&["create:shaft", "create:cogwheel", "create:large_cogwheel"])
        .build();
    r.block_entity_part(&simple, KineticEntity)
        .expect("native simple kinetic block entity");

    let motor = r
        .block_entity_type("create:motor")
        .blocks(&["create:creative_motor"])
        .build();
    r.block_entity_part(&motor, KineticEntity)
        .expect("native motor block entity");
}

pub fn standalone_models(event: &mut StandaloneModelsEvent<'_>) {
    event.models.push(SHAFT_HALF_MODEL.to_owned());
}

pub fn models_baked(host: &mut dyn ClientHost) {
    let Ok(id) = Identifier::parse(SHAFT_HALF_MODEL) else {
        return;
    };
    let model = host.render_assets().model(&id).ok();
    *SHAFT_HALF
        .write()
        .unwrap_or_else(|poison| poison.into_inner()) = model;
}
