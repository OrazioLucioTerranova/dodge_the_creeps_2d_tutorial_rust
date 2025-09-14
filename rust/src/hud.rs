use godot::{classes::{Button, CanvasLayer, ICanvasLayer, Label, Timer}, global::godot_error, obj::{Base, Gd, OnReady, WithBaseField, WithUserSignals}, prelude::{godot_api, GodotClass}};

#[derive(GodotClass)]
#[class(init, base=CanvasLayer)]
pub struct Hud {

    #[init(node = "MessageLabel")]
    message_label: OnReady<Gd<Label>>,

    #[init(node = "MessageTimer")]
    message_timer: OnReady<Gd<Timer>>,
    
    #[init(node = "ScoreLabel")]
    score_label: OnReady<Gd<Label>>,

    #[init(node = "StartButton")]
    start_button: OnReady<Gd<Button>>,

    base: Base<CanvasLayer>
}

#[godot_api]
impl Hud {

    #[signal]
    pub fn start_game();

    fn on_start_button_pressed(&mut self) {

        self.start_button.hide();
        self.signals().start_game().emit();
    
    }

    fn on_message_timer_timeout(&mut self) {

        self.message_label.hide();

    }

    #[func]
    pub fn show_message(&mut self, text: String) {

        self.message_label.set_text(&text);
        self.message_label.show();
        self.message_timer.start();

    }

    #[func]
    pub fn show_game_over(&mut self) {

        self.show_message("Game Over".to_string());

        let mut tree = match self.base().get_tree() {
            Some(tree) => tree,
            None => {
                godot_error!("Tree not found");
                return;
            }
        };

        let mut message_label = self.message_label.clone();
        let message_timer = self.message_timer.clone();
        let mut start_button = self.start_button.clone();

        godot::task::spawn(async move {
            message_timer.signals().timeout().to_future().await;

            message_label.set_text(&"Dodge the Creeps!".to_string());
            message_label.show();

            let timer = match tree.create_timer(1.0) {
                Some(timer) => timer,
                None => {
                    godot_error!("Error while creating timer");
                    return;
                },
            };

            godot::task::spawn(async move {
                timer.signals().timeout().to_future().await;
            });

            start_button.show();

        });        

    }

    #[func]
    pub fn update_score(&mut self, score: u64) {

        self.score_label.set_text(&score.to_string());

    }

}

#[godot_api]
impl ICanvasLayer for Hud {
    
    fn ready(&mut self) {

        self.message_timer.signals().timeout().connect_other(self, Self::on_message_timer_timeout);
        self.start_button.signals().pressed().connect_other(self, Self::on_start_button_pressed);

    }

}