//! Minimal kinetic network: shafts, cogwheels, gearbox, gearshift, clutch and
//! creative motor.
//!
//! Each ticking block entity derives its own speed from the block states around it:
//! motors generate 16 RPM, shafts and cogwheels transmit it coaxially, cogwheels
//! mesh with their neighbours, a gearbox turns its four side shafts by face, a
//! powered gearshift reverses one end, and a powered clutch takes rotation from one
//! side only. A later milestone can move this to a cached network.

use std::collections::{HashMap, VecDeque};
use std::sync::RwLock;

use mod_api::{
    BlockEntityEvent, BlockEntityPart, BlockEntitySubmitEvent, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockFace, BlockPart,
    BlockState, ClientHost, Compound, Direction, Host, Identifier, ItemPart, LevelHost, LevelRef,
    LevelSide, ModelRef, OnBlockPlacedByEvent, Registrar, ServerHost, StandaloneModelsEvent,
    StateForPlacementEvent, Tag,
};

const SPEED_KEY: &str = "Speed";
const INPUT_KEY: &str = "InputFace";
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
    Gearbox,
    Gearshift,
    Clutch,
}

impl Kind {
    fn of(id: &str) -> Option<Self> {
        match id {
            "create:shaft" => Some(Self::Shaft),
            "create:cogwheel" => Some(Self::Cogwheel),
            "create:large_cogwheel" => Some(Self::LargeCogwheel),
            "create:creative_motor" => Some(Self::Motor),
            "create:gearbox" => Some(Self::Gearbox),
            "create:gearshift" => Some(Self::Gearshift),
            "create:clutch" => Some(Self::Clutch),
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
    powered: bool,
}

impl Node {
    fn has_shaft_towards(self, face: Direction) -> bool {
        match self.kind {
            Kind::Motor => face == self.facing,
            Kind::Gearbox => face_axis(face) != self.axis,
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

fn face_from_name(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|direction| face_name(*direction) == name)
}

fn face_sign_value(face: Direction) -> f32 {
    match face {
        Direction::East | Direction::Up | Direction::South => 1.0,
        _ => -1.0,
    }
}

fn block_face_direction(face: BlockFace) -> Direction {
    match face {
        BlockFace::Down => Direction::Down,
        BlockFace::Up => Direction::Up,
        BlockFace::North => Direction::North,
        BlockFace::South => Direction::South,
        BlockFace::West => Direction::West,
        BlockFace::East => Direction::East,
        _ => Direction::South,
    }
}

fn axis_faces(axis: usize) -> [Direction; 2] {
    match axis {
        0 => [Direction::West, Direction::East],
        1 => [Direction::Down, Direction::Up],
        _ => [Direction::North, Direction::South],
    }
}

fn bool_name(value: bool) -> &'static str {
    if value { "true" } else { "false" }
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
            let facing = face_from_name(name)?;
            Some(Node {
                kind,
                axis: face_axis(facing),
                facing,
                powered: false,
            })
        }
        Kind::Gearshift | Kind::Clutch => Some(Node {
            kind,
            axis: axis_index(property(properties, "axis")?)?,
            facing: Direction::South,
            powered: property(properties, "powered") == Some("true"),
        }),
        _ => Some(Node {
            kind,
            axis: axis_index(property(properties, "axis")?)?,
            facing: Direction::South,
            powered: false,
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

/// How the shaft end on `face` turns relative to the block's own speed.
fn face_sign(node: Node, face: Direction) -> f32 {
    match node.kind {
        Kind::Gearbox => {
            let first = if node.axis == 0 { 1 } else { 0 };
            let sign = face_sign_value(face);
            if face_axis(face) == first {
                sign
            } else {
                -sign
            }
        }
        Kind::Gearshift if node.powered => face_sign_value(face),
        _ => 1.0,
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
            return Some(face_sign(from, direction) * face_sign(to, direction.opposite()));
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

/// Solve the ordinary connected kinetic component containing `origin`. A powered
/// clutch stops propagation: it is part of the network that reaches it, but nothing
/// crosses it to the other side.
fn solve_network(host: &dyn Host, level: LevelRef, origin: [i32; 3]) -> f32 {
    let Some(origin_node) = node_at(host, level, origin) else {
        return 0.0;
    };
    if origin_node.kind == Kind::Clutch && origin_node.powered {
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
        if node.kind == Kind::Clutch && node.powered {
            continue;
        }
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

/// A powered clutch takes rotation from the side that reaches it and passes none to
/// the other side. The side it used last time wins a tie, as the clutch stays
/// attached to its source.
fn solve_clutch(
    host: &dyn Host,
    level: LevelRef,
    origin: [i32; 3],
    node: Node,
    previous_input: Option<Direction>,
) -> (f32, Option<Direction>) {
    let mut matches: Vec<(Direction, f32)> = Vec::new();
    for face in axis_faces(node.axis) {
        let next = add(origin, face.normal());
        let Some(neighbor) = node_at(host, level, next) else {
            continue;
        };
        if !neighbor.has_shaft_towards(face.opposite()) {
            continue;
        }
        let neighbor_speed = solve_network(host, level, next);
        let speed = neighbor_speed * face_sign(neighbor, face.opposite());
        if speed.abs() > 0.0001 {
            matches.push((face, speed));
        }
    }
    if let Some(previous) = previous_input
        && let Some((face, speed)) = matches.iter().find(|(face, _)| *face == previous)
    {
        return (*speed, Some(*face));
    }
    if let Some((face, speed)) = matches.first() {
        return (*speed, Some(*face));
    }
    (0.0, None)
}

fn solve_speed(
    host: &dyn Host,
    origin: [i32; 3],
    previous_input: Option<Direction>,
) -> (f32, Option<Direction>) {
    let Some(level) = host.level(host.dimension()) else {
        return (0.0, None);
    };
    let Some(node) = node_at(host, level, origin) else {
        return (0.0, None);
    };
    if node.kind == Kind::Clutch && node.powered {
        return solve_clutch(host, level, origin, node, previous_input);
    }
    (solve_network(host, level, origin), None)
}

/// Create's `RotatedPillarKineticBlock.getPreferredAxis` / `DirectionalKineticBlock.getPreferredFacing`:
/// the side of a shaft end pointing into `pos`, when all such ends share one axis.
fn preferred_shaft(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Direction> {
    let mut first_axis = None;
    let mut preferred = None;
    for side in Direction::ALL {
        let next = add(pos, side.normal());
        let Some(neighbor) = node_at(host, level, next) else {
            continue;
        };
        if !neighbor.has_shaft_towards(side.opposite()) {
            continue;
        }
        let axis = face_axis(side);
        match first_axis {
            Some(first) if first != axis => return None,
            _ => first_axis = Some(axis),
        }
        preferred = Some(side);
    }
    preferred
}

/// The `axis` of a gearbox placed by the Vertical Gearbox item:
/// `VerticalGearboxItem.updateCustomBlockEntityTag`.
fn vertical_gearbox_axis(host: &dyn Host, level: LevelRef, pos: [i32; 3], yaw: f32) -> usize {
    let mut preferred_axis: Option<usize> = None;
    for side in [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ] {
        let next = add(pos, side.normal());
        let Some(neighbor) = node_at(host, level, next) else {
            continue;
        };
        if !neighbor.has_shaft_towards(side.opposite()) {
            continue;
        }
        let axis = face_axis(side);
        match preferred_axis {
            Some(previous) if previous != axis => {
                preferred_axis = None;
                break;
            }
            _ => preferred_axis = Some(axis),
        }
    }
    match preferred_axis {
        None => {
            let facing = looking(yaw, 0.0);
            if face_axis(facing) == 2 { 0 } else { 2 }
        }
        Some(0) => 2,
        Some(_) => 0,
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

fn input_of(nbt: &Compound) -> Option<Direction> {
    match nbt.get(&INPUT_KEY.into()) {
        Some(Tag::String(name)) => face_from_name(&name.to_string_lossy()),
        _ => None,
    }
}

fn set_input(nbt: &mut Compound, input: Option<Direction>) {
    let name = input.map(face_name).unwrap_or("");
    nbt.insert(INPUT_KEY.into(), Tag::String(name.into()));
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

fn draw_half(
    draw: &mut dyn mod_api::BlockEntityDrawContext,
    face: Direction,
    turn: f32,
    phase: f32,
) {
    draw.spin(axis_unit(face_axis(face)), CENTRE, turn, phase);
    draw.push();
    face_south(draw, face);
    if let Some(model) = *SHAFT_HALF
        .read()
        .unwrap_or_else(|poison| poison.into_inner())
    {
        let _ = draw.model(model, 0xFFFF_FFFF);
    }
    draw.pop();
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
    let phase = rotation_phase(event.pos, node.axis, kind == Kind::LargeCogwheel);
    let draw = &mut *event.draw;

    match kind {
        Kind::Shaft | Kind::Cogwheel | Kind::LargeCogwheel => {
            let Some(key) = host.block_state_id(event.block).map(|state| state.block()) else {
                return;
            };
            draw.spin(axis_unit(node.axis), CENTRE, turn, phase);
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
            draw_half(draw, node.facing, turn, phase);
        }
        Kind::Gearbox => {
            let Some(key) = host.block_state_id(event.block).map(|state| state.block()) else {
                return;
            };
            let _ = draw.block(key, &[("axis", axis_name(node.axis))]);
            for face in Direction::ALL {
                if face_axis(face) == node.axis {
                    continue;
                }
                draw_half(draw, face, turn * face_sign(node, face), phase);
            }
        }
        Kind::Gearshift | Kind::Clutch => {
            let input = input_of(&event.entity.nbt);
            for face in axis_faces(node.axis) {
                let modifier = match kind {
                    Kind::Gearshift if node.powered => face_sign(node, face),
                    Kind::Clutch if node.powered => {
                        if input == Some(face) { 1.0 } else { 0.0 }
                    }
                    _ => 1.0,
                };
                draw_half(draw, face, turn * modifier, phase);
            }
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
            // GearboxBlock.getStateForPlacement always starts on the Y axis; the
            // Vertical Gearbox item corrects it right after placement.
            Kind::Gearbox => ("axis", "y"),
            _ => {
                let axis = face_axis(looking(context.yaw, context.pitch));
                ("axis", axis_name(axis))
            }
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
        let pos = event.pos;
        let previous_speed = speed_of(&event.entity.nbt);
        let previous_input = input_of(&event.entity.nbt);
        let Some(level) = host.level(host.dimension()) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };
        let Some(mut node) = node_at(&*host, level, pos) else {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        };

        let mut changed = false;
        if matches!(node.kind, Kind::Gearshift | Kind::Clutch) {
            let powered = level.has_neighbor_signal(&*host, pos);
            if powered != node.powered {
                let _ = host.set_block_property(pos, "powered", bool_name(powered));
                node.powered = powered;
                changed = true;
            }
        }

        let (speed, input) = solve_speed(&*host, pos, previous_input);
        if (speed - previous_speed).abs() >= 0.001 {
            set_speed(&mut event.entity.nbt, speed);
            changed = true;
        }
        if node.kind == Kind::Clutch {
            let input = if node.powered { input } else { None };
            if input != previous_input {
                set_input(&mut event.entity.nbt, input);
                changed = true;
            }
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        host.block_entity_sync(pos);
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = Compound::new();
        set_speed(&mut tag, speed_of(&event.entity.nbt));
        if event.entity.id() == "create:clutch" {
            set_input(&mut tag, input_of(&event.entity.nbt));
        }
        Some(tag)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        draw_entity(host, event);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlacementKind {
    Axis,
    Motor,
    VerticalGearbox,
}

struct PlaceItem {
    kind: PlacementKind,
}

#[mod_api::horizon_part]
impl ItemPart for PlaceItem {
    fn on_block_placed_by(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnBlockPlacedByEvent<'_>,
    ) {
        let sneaking = event
            .placer
            .and_then(|player| player.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(node) = node_at(&*host, level, event.pos) else {
            return;
        };
        match self.kind {
            PlacementKind::Axis => {
                let Some(preferred) = preferred_shaft(&*host, level, event.pos) else {
                    return;
                };
                let axis = if sneaking {
                    face_axis(block_face_direction(event.face))
                } else {
                    face_axis(preferred)
                };
                if node.axis != axis {
                    let _ = host.set_block_property(event.pos, "axis", axis_name(axis));
                }
            }
            PlacementKind::Motor => {
                if sneaking {
                    return;
                }
                let Some(preferred) = preferred_shaft(&*host, level, event.pos) else {
                    return;
                };
                if node.facing != preferred {
                    let _ = host.set_block_property(event.pos, "facing", face_name(preferred));
                }
            }
            PlacementKind::VerticalGearbox => {
                let yaw = event
                    .placer
                    .and_then(|player| player.entity().body_yaw(&*host))
                    .unwrap_or(0.0);
                let axis = vertical_gearbox_axis(&*host, level, event.pos, yaw);
                if node.axis != axis {
                    let _ = host.set_block_property(event.pos, "axis", axis_name(axis));
                }
            }
        }
    }
}

const BLOCKS: [(&str, Kind); 7] = [
    ("create:shaft", Kind::Shaft),
    ("create:cogwheel", Kind::Cogwheel),
    ("create:large_cogwheel", Kind::LargeCogwheel),
    ("create:creative_motor", Kind::Motor),
    ("create:gearbox", Kind::Gearbox),
    ("create:gearshift", Kind::Gearshift),
    ("create:clutch", Kind::Clutch),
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

    for id in ["create:gearbox", "create:gearshift", "create:clutch"] {
        let kind = r.block_entity_type(id).blocks(&[id]).build();
        r.block_entity_part(&kind, KineticEntity)
            .expect("native transmission block entity");
    }

    for (id, kind) in [
        ("create:shaft", PlacementKind::Axis),
        ("create:cogwheel", PlacementKind::Axis),
        ("create:large_cogwheel", PlacementKind::Axis),
        ("create:gearshift", PlacementKind::Axis),
        ("create:clutch", PlacementKind::Axis),
        ("create:creative_motor", PlacementKind::Motor),
        ("create:vertical_gearbox", PlacementKind::VerticalGearbox),
    ] {
        let item = r.item_key(id);
        r.item_part(item, PlaceItem { kind });
    }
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
