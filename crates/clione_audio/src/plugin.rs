use clione_core::{App, Assets, Plugin, ScheduleStage, SystemContext, SystemSet, Time};

use crate::{
    AudioFinished, AudioOutput, AudioPlayer, AudioSettings, AudioSource, FinishAction, PlaySound,
};

/// Systems that start, update, and stop sounds during `PostUpdate`.
pub struct AudioSet;

impl SystemSet for AudioSet {}

/// A plugin that provides audio handling capabilities for the Clione game engine.
///
/// It installs [`AudioOutput`], [`AudioSettings`], and an
/// `Assets<&'static str, AudioSource>` collection, keeping any that already
/// exist, and registers the [`PlaySound`] and [`AudioFinished`] messages.
pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        if app.world().resource::<AudioOutput>().is_none() {
            app.insert_resource(AudioOutput::open_default());
        }
        if app.world().resource::<AudioSettings>().is_none() {
            app.insert_resource(AudioSettings::default());
        }
        if app
            .world()
            .resource::<Assets<&'static str, AudioSource>>()
            .is_none()
        {
            app.insert_resource(Assets::<&'static str, AudioSource>::new());
        }
        app.add_message::<PlaySound>()
            .add_message::<AudioFinished>();
        app.add_systems_in_set(ScheduleStage::PostUpdate, AudioSet, update_audio)
            .expect("audio update system must be registered once");
    }
}

fn update_audio(context: &mut SystemContext) {
    let delta = context
        .resource::<Time>()
        .map(Time::delta)
        .unwrap_or_default();
    let settings = context
        .resource::<AudioSettings>()
        .copied()
        .unwrap_or_default();
    let Some(output) = context.resource_mut::<AudioOutput>() else {
        return;
    };
    output.advance(delta, |_| {});

    let players = context.query::<&AudioPlayer>();
    output.retain_entities(|entity| players.get(entity).is_some());
    let mut finished = Vec::new();
    for (entity, player) in players.iter() {
        if output.sync_player(entity, player, &settings) {
            finished.push((entity, player.on_finish));
        }
    }

    if let Some(mut requests) = context.message_reader::<PlaySound>() {
        for request in requests.read() {
            output.play_one_shot(request);
        }
    }
    output.sync_one_shots(&settings);

    if finished.is_empty() {
        return;
    }
    let mut writer = context.message_writer::<AudioFinished>();
    let commands = context.commands();
    for (entity, action) in finished {
        writer.write(AudioFinished { entity });
        match action {
            FinishAction::Keep => {}
            FinishAction::Remove => commands.remove::<AudioPlayer>(entity),
            FinishAction::Despawn => commands.despawn(entity),
        }
    }
}
