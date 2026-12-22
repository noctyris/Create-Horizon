//! Create for Horizon — clean rewrite.
//!
//! Milestone M1: one real Create block proves the content, asset and hook pipeline
//! before the kinetics work starts.

use mod_api::{
    BlockPart, Hooks, InteractionResult, Registrar, RegistrationContext, ServerHost, Text,
    UseWithoutItemEvent,
};

const TEST_BLOCK: &str = "create:andesite_casing";

/// Empty-hand answer on the test block: proves the native Part is attached and called.
struct CasingTest;

#[mod_api::horizon_part]
impl BlockPart for CasingTest {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // The game also calls this hook with an item in hand; let item use
        // (placing the casing, for example) fall through then.
        if event.click.stack.is_some() {
            return None;
        }
        let player = host.player(event.click.player)?;
        let _ = player.action_bar(
            host,
            Text::literal("Create rewrite: andesite casing OK".to_owned()),
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let block = r.block_key(TEST_BLOCK);
        r.block_part(block, CasingTest);
    }
}
