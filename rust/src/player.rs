use godot::{builtin::{Variant, Vector2}, classes::{AnimatedSprite2D, Area2D, CollisionShape2D, IArea2D, Input, Node2D}, global::godot_print, obj::{Base, Gd, OnReady, WithBaseField, WithUserSignals}, prelude::{godot_api, GodotClass}};


#[derive(GodotClass)]
#[class(init, base=Area2D)]
pub struct Player {
    speed: f64,
    screen_size: Vector2,

    #[init(node = "AnimatedSprite2D")]
    animated_sprite_2d: OnReady<Gd<AnimatedSprite2D>>,

    #[init(node = "CollisionShape2D")]
    collision_shape_2d: OnReady<Gd<CollisionShape2D>>,

    base: Base<Area2D>
}

#[godot_api]
impl Player {

    fn on_body_entered(&mut self, _body: Gd<Node2D>) {

        self.base_mut().hide();
        self.signals().hit().emit();

        self.collision_shape_2d.set_deferred("disabled", &Variant::from(true));

    }

    #[signal]
    pub fn hit();

    #[func]
    pub fn start(&mut self, pos: Vector2) {

        self.base_mut().set_position(pos);
        self.base_mut().show();

        self.collision_shape_2d.set_disabled(false);
    
    }

}

#[godot_api]
impl IArea2D for Player {

    fn ready(&mut self) {

        self.speed = 400.0;
        self.screen_size = Vector2::ZERO;

        match self.base().get_viewport() {
            Some(viewport) => {
                let screen_size = viewport.get_visible_rect().size;
                self.screen_size = screen_size;
            },
            None => {}
        }

        self.base().signals().body_entered().connect_other(self, Self::on_body_entered);

        self.base_mut().hide();
        
        godot_print!("Player instantiated");
    }

    fn process(&mut self, delta: f64) {
        
        let mut velocity = Vector2::ZERO;

        if Input::singleton().is_action_pressed("ui_right") {
            velocity.x += 1.0;
        }

        if Input::singleton().is_action_pressed("ui_left") {
            velocity.x -= 1.0;
        }

        if Input::singleton().is_action_pressed("ui_up") {
            velocity.y -= 1.0;
        }

        if Input::singleton().is_action_pressed("ui_down") {
            velocity.y += 1.0;
        }

        if velocity.length() > 0.0 {
            velocity = velocity.normalized() * self.speed as f32;
            self.animated_sprite_2d.play();
        }
        else {
            self.animated_sprite_2d.stop();
        }

        let position = self.base().get_position() + (velocity * delta as f32);
        let position = position.clamp(Vector2::ZERO, self.screen_size);

        self.base_mut().set_position(position);

        if velocity.x != 0.0 {
            self.animated_sprite_2d.set_animation("walk");
            self.animated_sprite_2d.set_flip_v(false);
            self.animated_sprite_2d.set_flip_h(velocity.x < 0.0);
        }
        else if velocity.y != 0.0 {
            self.animated_sprite_2d.set_animation("up");
            self.animated_sprite_2d.set_flip_v(velocity.y > 0.0);
        }

    }

}