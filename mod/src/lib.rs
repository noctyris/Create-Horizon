//! Create for Horizon — clean rewrite.
//!
//! Milestone M1: one real Create block proves the content, asset and hook pipeline.
//! Milestone M2: first kinetic blocks (shaft, cogwheels, creative motor).

use mod_api::{
    BlockPart, Hooks, InteractionResult, Registrar, RegistrationContext, ServerHost, Text,
    UseWithoutItemEvent,
};

mod kinetic;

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
        kinetic::register(r);
    }

    fn standalone_models(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::StandaloneModelsEvent<'_>,
    ) {
        kinetic::standalone_models(event);
    }

    fn model_baking_completed(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ModelBakingCompletedEvent,
    ) {
        kinetic::models_baked(host);
    }
}
