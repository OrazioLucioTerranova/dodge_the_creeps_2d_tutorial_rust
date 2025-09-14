use std::f32::consts::PI;

use godot::{builtin::Vector2, classes::{AudioStreamPlayer, INode, Marker2D, Node, PackedScene, PathFollow2D, Timer}, global::godot_error, obj::{Base, Gd, OnReady, WithBaseField}, prelude::{godot_api, GodotClass}};

use crate::{hud::Hud, mob::Mob, player::Player};

#[derive(GodotClass)]
#[class(init, base=Node)]
struct MainScene {

    score: u64,

    #[init(node = "DeathSound")]
    death_sound: OnReady<Gd<AudioStreamPlayer>>,

    #[init(node = "MobPath/MobSpawnLocation")]
    mob_spawn_location: OnReady<Gd<PathFollow2D>>,

    #[init(load = "res://Mob.tscn")]
    mob_scene: OnReady<Gd<PackedScene>>,

    #[init(node = "Music")]
    music: OnReady<Gd<AudioStreamPlayer>>,

    #[init(node = "HUD")]
    hud: OnReady<Gd<Hud>>,

    #[init(node = "Player")]
    player: OnReady<Gd<Player>>,

    #[init(node = "MobTimer")]
    mob_timer: OnReady<Gd<Timer>>,

    #[init(node = "ScoreTimer")]
    score_timer: OnReady<Gd<Timer>>,

    #[init(node = "StartTimer")]
    start_timer: OnReady<Gd<Timer>>,

    #[init(node = "StartPosition")]
    start_position: OnReady<Gd<Marker2D>>,

    base: Base<Node>
}

#[godot_api]
impl MainScene {

    fn game_over(&mut self) {

        self.music.stop();
        self.death_sound.play();
        self.score_timer.stop();
        self.mob_timer.stop();
        self.hud.bind_mut().show_game_over();

    }

    fn new_game(&mut self) {

        self.score = 0;

        match self.base().get_tree() {
            Some(mut tree) => {
                tree.call_group("mobs", "queue_free", &[]);
            },
            None => {
                godot_error!("Error while retrieving scene tree");
            },
        }

        self.player.bind_mut().start(self.start_position.get_position());
        self.hud.bind_mut().update_score(self.score);
        self.hud.bind_mut().show_message("Get Ready".to_string());
        self.music.play();

        self.start_timer.start();

    }

    fn on_mob_timer_timeout(&mut self) {

        let mut mob = self.mob_scene.instantiate_as::<Mob>();

        self.mob_spawn_location.set_progress_ratio(rand::random::<f32>());

        mob.set_position(self.mob_spawn_location.get_position());

        let mut direction = self.mob_spawn_location.get_rotation() + PI / 2.0;

        direction += rand::random_range(-PI/4.0..PI/4.0);

        mob.set_rotation(direction);

        let velocity = Vector2{x: rand::random_range(150.0..250.0), y: 0.0};
        mob.set_linear_velocity(velocity.rotated(direction));

        self.base_mut().add_child(&mob);
        
    }

    fn on_score_timer_timeout(&mut self) {

        self.score += 1;
        self.hud.bind_mut().update_score(self.score);

    }

    fn on_start_timer_timeout(&mut self) {

        self.score_timer.start();
        self.mob_timer.start();

    }

}

#[godot_api]
impl INode for MainScene {

    fn ready(&mut self) {

        self.score = 0;

        self.player.signals().hit().connect_other(self, Self::game_over);
        self.score_timer.signals().timeout().connect_other(self, Self::on_score_timer_timeout);
        self.mob_timer.signals().timeout().connect_other(self, Self::on_mob_timer_timeout);
        self.start_timer.signals().timeout().connect_other(self, Self::on_start_timer_timeout);
        self.hud.signals().start_game().connect_other(self, Self::new_game);

    }

}