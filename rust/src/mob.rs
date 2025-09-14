use godot::{classes::{VisibleOnScreenNotifier2D, AnimatedSprite2D, IRigidBody2D, RigidBody2D}, global::godot_error, obj::{Base, WithBaseField}, prelude::{godot_api, GodotClass}};

#[derive(GodotClass)]
#[class(base=RigidBody2D)]
pub struct Mob {
    base: Base<RigidBody2D>
}

#[godot_api]
impl Mob {

    fn on_visible_on_screen_notifier_2d_screen_exited(&mut self) {
        self.base_mut().queue_free();
    }

}

#[godot_api]
impl IRigidBody2D for Mob {

    fn init(base: Base<RigidBody2D>) -> Self {
        Mob {
            base 
        }
    }

    fn ready(&mut self) {

        match self.base_mut().try_get_node_as::<AnimatedSprite2D>("AnimatedSprite2D") {
            Some(mut node) => {
                match node.get_sprite_frames() {
                    Some(sprite_frames) => {
                        let mob_types = sprite_frames.get_animation_names().to_vec();
                        let animation = &mob_types[rand::random_range(..mob_types.len())];
                        node.set_animation(&animation.to_string());
                        node.play();
                    }
                    None => {
                        godot_error!("SpriteFrames not found");
                    }
                }
            },
            None => {
                godot_error!("AnimatedSprite2D node not found");
            }
        };

        match self.base().try_get_node_as::<VisibleOnScreenNotifier2D>("VisibleOnScreenNotifier2D") {
            Some(node) => {
                node.signals().screen_exited().connect_other(self, Self::on_visible_on_screen_notifier_2d_screen_exited);
            },
            None => {
                godot_error!("VisibleOnScreenNotifier2D node not found");
            }
        }
        

    }

}