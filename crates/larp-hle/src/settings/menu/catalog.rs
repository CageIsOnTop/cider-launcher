//! The rows in F10. The game definitions own the values and how they apply.
use std::borrow::Cow;

use larp_game::settings::{Choice, Page, Setting};
use crate::settings::definitions;

use crate::modules::gameinput::mnk;
use crate::modules::gameinput::remap::Set;

use super::controls::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Graphics,
    Display,
    Controls,
    KeyBindings,
    Controller,
    DualSense,
    Advanced,
}

impl Tab {
    pub(super) const ALL: [Tab; 7] = [
        Self::Graphics, Self::Display, Self::Controls, Self::KeyBindings, Self::Controller, Self::DualSense,
        Self::Advanced,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Graphics => "Graphics",
            Self::Display => "Display",
            Self::Controls => "Controls",
            Self::KeyBindings => "Key bindings",
            Self::Controller => "Controller",
            Self::DualSense => "DualSense",
            Self::Advanced => "Advanced",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Option(&'static str),
    Control(Id),
    /// One of [`PAD_ACTIONS`], or [`RESET_BUTTONS`].
    Pad(u8),
}

pub(super) struct Group {
    pub title: &'static str,
    pub note: Option<&'static str>,
    pub major: bool,
    pub items: &'static [Item],
}

const fn group(title: &'static str, items: &'static [Item]) -> Group {
    Group { title, items, note: None, major: false }
}

/// What the DualSense tab says at its top while no PlayStation controller is
/// connected.
pub(super) const FOR_PLAYSTATION: &str = "For PlayStation controllers.";

/// What only PlayStation controllers have. The text of what a PS4 controller
/// can use too says so; the rest needs a DualSense.
const PLAYSTATION: &[Group] = &[
    group("Controller", &[
        Item::Option("controller_connection"), Item::Option("controller_vibration_strength"),
        Item::Option("controller_haptics_boost"),
        Item::Option("controller_trigger_strength"), Item::Option("controller_trigger_aim"),
        Item::Option("controller_trigger_shoot"), Item::Option("controller_trigger_brake"),
        Item::Option("controller_trigger_gas"), Item::Option("controller_trigger_stiffness"),
    ]),
    group("Sound and light", &[
        Item::Option("controller_speaker"), Item::Option("controller_speaker_volume"),
        Item::Option("controller_mute_button"), Item::Option("controller_speaker_phone"),
        Item::Option("controller_cop_scanner"), Item::Option("controller_light_bar"),
        Item::Option("controller_light_bar_color"), Item::Option("controller_light_bar_jason"),
        Item::Option("controller_light_bar_lucia"), Item::Option("controller_wanted_stars"),
    ]),
    group("Touchpad", &[
        Item::Option("controller_touchpad"), Item::Option("controller_touchpad_sensitivity"),
        Item::Option("controller_touchpad_invert"), Item::Option("controller_swipe_up"),
        Item::Option("controller_swipe_up_hold"), Item::Option("controller_swipe_down"),
        Item::Option("controller_swipe_down_hold"), Item::Option("controller_swipe_left"),
        Item::Option("controller_swipe_left_hold"), Item::Option("controller_swipe_right"),
        Item::Option("controller_swipe_right_hold"),
    ]),
];

/// Whether a setting can do something in this run. One whose controller is not
/// connected still shows.
pub(super) fn usable(key: &str) -> bool {
    match key {
        // Not with the adaptive triggers turned off in the launcher.
        "controller_trigger_aim" | "controller_trigger_shoot" | "controller_trigger_brake" | "controller_trigger_gas"
        | "controller_trigger_stiffness" => cfg!(test) || crate::modules::gameinput::adaptive_triggers_available(),
        _ => true,
    }
}

/// One trigger's own strength, which is Trigger strength's until it is set.
pub(super) fn follows_trigger_strength(def: &Setting) -> bool {
    def.target.layer_default() == Some("match trigger strength")
}

/// "light bar color" as "Light bar color".
pub(super) fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

pub(super) fn groups(tab: Tab) -> &'static [Group] {
    match tab {
        Tab::Graphics => &[IMAGE, SMOOTHNESS, DETAIL, EFFECTS, EXPERIMENTAL],
        Tab::Display => &[SCREEN, BACKGROUND, BRIGHTNESS, CAMERA, OVERLAYS],
        Tab::Controls => CONTROLS,
        Tab::KeyBindings => BINDINGS,
        Tab::Controller => BUTTONS,
        Tab::DualSense => PLAYSTATION,
        Tab::Advanced => &[RENDERING, OVERRIDES, SHADOWS, LIGHTING, WATER, TEXTURES, WORLD],
    }
}

const OVERRIDES: Group = Group {
    title: "Engine overrides",
    note: Some("Leftover console settings nobody has tested on PC. Some do nothing, and some can break the picture."),
    major: true,
    items: &[],
};

const CONTROLS: &[Group] = &[
    group("Mouse", &[
        Item::Control(Id::AimSensitivity),
        Item::Control(Id::StickSensitivity),
        Item::Control(Id::InvertY),
        Item::Control(Id::WheelWeaponSwitch),
    ]),
    group("Keyboard", &[
        Item::Control(Id::SprintMode),
        Item::Control(Id::NativeActions),
        Item::Control(Id::AutoPadLayout),
        Item::Control(Id::PromptStyle),
    ]),
    group("Driving", &[
        Item::Control(Id::KeyboardDriving),
        Item::Control(Id::VehicleAutoCenter),
        Item::Control(Id::GasRamp),
    ]),
    group("Aircraft", &[Item::Control(Id::AircraftBumperYaw), Item::Control(Id::AircraftTenkeyless)]),
    CONTROLLER,
];

// Resolve names at compile time so rearranging mnk::CONTROLS cannot move a binding to the wrong group.
const fn bind(key: &str) -> Item {
    let mut i = 0;
    while i < mnk::CONTROLS.len() {
        let candidate = mnk::CONTROLS[i].key.as_bytes();
        if candidate.len() == key.len() {
            let mut j = 0;
            while j < key.len() && candidate[j] == key.as_bytes()[j] {
                j += 1;
            }
            if j == key.len() {
                return Item::Control(Id::Bind(i));
            }
        }
        i += 1;
    }
    panic!("unknown binding")
}

const BINDINGS: &[Group] = &[
    group("On foot", &[
        bind("MoveUp"), bind("MoveDown"), bind("MoveLeft"), bind("MoveRight"),
        bind("A"), bind("X"), bind("LS"), bind("RS"), bind("Dive"), bind("Sprint"),
    ]),
    group("Combat", &[
        bind("RT"), bind("LT"), bind("B"), bind("LB"), bind("RB"),
        bind("QuickThrow"), bind("SwitchShoulder"), bind("Focus"),
    ]),
    group("Vehicles", &[
        bind("Y"), bind("Handbrake"), bind("Horn"), bind("Headlights"), bind("VehicleAim"),
    ]),
    group("Aircraft", &[
        bind("AircraftYawLeft"), bind("AircraftYawRight"), bind("AircraftPitchForward"),
        bind("AircraftPitchBack"), bind("AircraftGear"), bind("AircraftRollLeft"),
        bind("AircraftRollRight"), bind("AircraftFire"),
    ]),
    group("Phone and menus", &[
        bind("DpadRight"), bind("DpadUp"), bind("View"), bind("Menu"), bind("DpadDown"), bind("DpadLeft"),
    ]),
    group("Minigames", &[
        bind("RightStickMouse"), bind("LookUp"), bind("LookDown"), bind("LookLeft"), bind("LookRight"),
    ]),
    group("Defaults", &[Item::Control(Id::ResetDefaults)]),
];

/// What works with every controller. The sticks are in the Controls tab.
///
/// Each row is an action of the game, as the Key bindings tab lists them: the
/// row shows which buttons do it now in its set (see
/// `crate::modules::gameinput::remap::Set`) and binds another (see
/// `change::bind_button`). Swimming is on foot: the game does not say when the
/// player swims.
const BUTTONS: &[Group] = &[
    group("On foot", &[Item::Pad(0), Item::Pad(1), Item::Pad(2), Item::Pad(3), Item::Pad(4), Item::Pad(5), Item::Pad(6)]),
    group("Combat", &[Item::Pad(7), Item::Pad(8), Item::Pad(9), Item::Pad(10), Item::Pad(11)]),
    group("Driving", &[
        Item::Pad(12), Item::Pad(13), Item::Pad(14), Item::Pad(15), Item::Pad(16), Item::Pad(17), Item::Pad(18),
        Item::Pad(19), Item::Pad(20), Item::Pad(21),
    ]),
    Group {
        title: "Flying",
        note: Some(FLYING),
        major: false,
        items: &[
            Item::Pad(22), Item::Pad(23), Item::Pad(24), Item::Pad(25), Item::Pad(26), Item::Pad(27), Item::Pad(28),
            Item::Pad(29),
        ],
    },
    Group {
        title: "Boats and swimming",
        note: Some(SWIMMING),
        major: false,
        items: &[
            Item::Pad(30), Item::Pad(31), Item::Pad(32), Item::Pad(33), Item::Pad(34), Item::Pad(35), Item::Pad(36),
            Item::Pad(37),
        ],
    },
    group("Phone and menus", &[Item::Pad(38), Item::Pad(39), Item::Pad(40), Item::Pad(41)]),
    group("DualSense Edge", &[
        Item::Option("controller_edge_left_paddle"), Item::Option("controller_edge_right_paddle"),
        Item::Option("controller_edge_left_fn"), Item::Option("controller_edge_right_fn"),
    ]),
    group("Defaults", &[Item::Pad(RESET_BUTTONS)]),
];

/// Under Flying.
const FLYING: &str = "With Aircraft bumper yaw on (under Controls), L1 and R1 turn the aircraft, Cross fires and Square opens the weapon wheel.";
/// Under Boats and swimming.
const SWIMMING: &str = "Swimming shares its buttons with On foot, so a change here changes both.";

/// The row that puts every action back on its own button, in every set.
pub(super) const RESET_BUTTONS: u8 = u8::MAX;

/// The words of row `at` of the Controller tab.
pub(super) fn pad_words(at: u8) -> Words {
    match PAD_ACTIONS.get(usize::from(at)) {
        Some(a) => a.words,
        None => Words {
            label: "Reset controller buttons",
            about: "Sets all controller buttons back to how they started, on foot and in every vehicle.",
        },
    }
}

/// A row of the Controller tab: an action, the set of buttons it is done with
/// (`None`: every set alike), and the button that does it by default, in the
/// order remapping has.
#[derive(Clone, Copy, Debug)]
pub(super) struct PadAction {
    pub words: Words,
    pub set: Option<Set>,
    pub button: usize,
}

impl PadAction {
    /// The same action while "Aircraft bumper yaw" is on: L1 and R1 turn the
    /// nose and Cross fires, so those are the buttons the row is about.
    pub(super) const fn with_bumper_yaw(self) -> Self {
        let button = match (self.set, self.button) {
            (Some(Set::Fly), 2) => 4,
            (Some(Set::Fly), 1) => 5,
            (Some(Set::Fly), 5) => 0,
            (_, button) => button,
        };
        Self { button, ..self }
    }
}

/// What binding an action row does, after what the action is.
macro_rules! pad {
    ($label:literal, $set:expr, $button:literal, $about:literal) => {
        PadAction {
            words: Words {
                label: $label,
                about: concat!(
                    $about,
                    " To change it, press Cross or Enter, then the new button. The two actions swap. Esc cancels."
                ),
            },
            set: $set,
            button: $button,
        }
    };
}

/// The Controller tab's actions, by their [`Item::Pad`] number.
pub(super) const PAD_ACTIONS: &[PadAction] = &[
    pad!("Sprint / Confirm", Some(Set::Foot), 0, "Run, swim faster, and say yes in menus."),
    pad!("Jump / Climb", Some(Set::Foot), 2, "Jump, or climb what is in front of you."),
    pad!("Crouch", Some(Set::Foot), 8, "Duck down, or stand back up."),
    pad!("Look behind", Some(Set::Foot), 9, "See what is behind you."),
    pad!("Enter vehicle", Some(Set::Foot), 3, "Climb into a vehicle."),
    pad!("Interact", Some(Set::Foot), 13, "Use what is near you, or open the partner menu."),
    pad!("D-pad left", Some(Set::Foot), 12, "Does what the game shows for left on the D-pad."),
    pad!("Fire", Some(Set::Foot), 7, "Shoot, or attack up close."),
    pad!("Aim", Some(Set::Foot), 6, "Point your weapon."),
    pad!("Reload / Cancel", Some(Set::Foot), 1, "Reload, go back in menus, or hit someone."),
    pad!("Weapon wheel", Some(Set::Foot), 4, "Hold it to pick a weapon."),
    pad!("Take cover", Some(Set::Foot), 5, "Hide behind something."),
    pad!("Accelerate", Some(Set::Drive), 7, "Speed up a car or bike."),
    pad!("Brake", Some(Set::Drive), 6, "Slow down a car or bike."),
    pad!("Handbrake", Some(Set::Drive), 0, "Pull the handbrake."),
    pad!("Horn", Some(Set::Drive), 8, "Sound the horn."),
    pad!("Fire from vehicle", Some(Set::Drive), 5, "Shoot from a car or bike."),
    pad!("Weapon wheel", Some(Set::Drive), 4, "Hold it to pick a weapon while you drive."),
    pad!("Look behind", Some(Set::Drive), 9, "See what is behind your car or bike."),
    pad!("Radio", Some(Set::Drive), 12, "Use the radio."),
    pad!("Headlights", Some(Set::Drive), 13, "Switch the headlights."),
    pad!("Exit vehicle", Some(Set::Drive), 3, "Leave the car or bike."),
    pad!("Throttle / Accelerate", Some(Set::Fly), 7, "Add power in a plane, helicopter or blimp."),
    pad!("Yaw left", Some(Set::Fly), 2, "Swing the nose to the left."),
    pad!("Yaw right", Some(Set::Fly), 1, "Swing the nose to the right."),
    pad!("Fire", Some(Set::Fly), 5, "Shoot from the aircraft."),
    pad!("Landing gear", Some(Set::Fly), 8, "Put the wheels up or down."),
    pad!("Exit aircraft", Some(Set::Fly), 3, "Leave the aircraft."),
    pad!("Drone up", Some(Set::Drone), 7, "Make a drone go up. Drones use buttons of their own."),
    pad!("Drone down", Some(Set::Drone), 6, "Make a drone go down. Drones use buttons of their own."),
    pad!("Accelerate", Some(Set::Boat), 7, "Speed up a boat."),
    pad!("Brake", Some(Set::Boat), 6, "Slow down a boat."),
    pad!("Boat jump", Some(Set::Boat), 2, "Make the boat jump."),
    pad!("Horn", Some(Set::Boat), 8, "Sound the boat's horn."),
    pad!("Fire from boat", Some(Set::Boat), 5, "Shoot from a boat."),
    pad!("Look behind", Some(Set::Boat), 9, "See what is behind your boat."),
    pad!("Exit boat", Some(Set::Boat), 3, "Leave the boat."),
    pad!("Swim faster", Some(Set::Foot), 0, "Swim faster. Shares its button with Sprint / Confirm on foot."),
    pad!("Phone", None, 10, "Take out your phone, or go up in menus. The same on foot and in vehicles."),
    pad!("Quick navigation", None, 11, "Hold it to open quick navigation. The same on foot and in vehicles."),
    pad!("Map", None, 15, "See the map. The same on foot and in vehicles."),
    pad!("Pause menu", None, 14, "Pause the game. The same on foot and in vehicles."),
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Words {
    pub label: &'static str,
    pub about: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind { Stepper, Switch, Slider, Fixed }

struct Entry {
    words: Words,
    kind: Kind,
    visible: fn(&dyn Fn(&str) -> f64) -> bool,
    descending: bool,
}

const fn row(label: &'static str, about: &'static str) -> Entry {
    Entry { words: Words { label, about }, kind: Kind::Stepper, visible: |_| true, descending: false }
}

impl Entry {
    const fn when(mut self, visible: fn(&dyn Fn(&str) -> f64) -> bool) -> Self {
        self.visible = visible;
        self
    }

    const fn slider(mut self) -> Self {
        self.kind = Kind::Slider;
        self
    }

    const fn reverse(mut self) -> Self {
        self.descending = true;
        self
    }
}

// Keep each key in one place, both for the ordered group and for lookup by key.
macro_rules! options {
    ($($group:ident($title:literal) { $($key:literal => $row:expr,)+ })+) => {
        $(const $group: Group = group($title, &[$(Item::Option($key)),+]);)+

        fn entry(key: &str) -> Option<Entry> {
            match key {
                $($($key => Some(const { $row }),)+)+
                _ => None,
            }
        }
    };
}

options! {
    IMAGE("Image quality") {
        "upscaler" => row("Upscaling",
            "Draws the game smaller, then enlarges it to fit your screen, for more FPS. DLSS needs an RTX card. \
             TAAU is the one built into the game."),
        "upscaler_mode" => row("Upscaling mode",
            "The lower the mode, the more FPS you get and the softer the picture. Native draws at full size, so it \
             looks best and runs slowest.")
            .when(|v| v("upscaler") > 0.0),
        "upscaler_sharpening" => row("Sharpness",
            "Makes edges stand out more. Turn it down if you see bright outlines around things.")
            .slider().when(|v| v("upscaler") > 0.0),
        "upscaler_sharpener" => row("Sharpening filter",
            "How edges are sharpened. RCAS and NIS work with DLSS and FSR. CAS only works with DLSS.")
            .when(|v| v("upscaler") > 0.0 && v("upscaler_sharpening") > 0.0),
        "ray_reconstruction" => row("Ray Reconstruction",
            "Uses DLSS AI to clean up grainy reflections and shadows. Uses more video memory."),
        "raw_reflections" => row("Raw reflections",
            "Clearer reflections, above all on water, but fewer FPS. Needs DLSS and Ray Reconstruction, which stay \
             on while this runs. If it fails while you play, restart the game to get your FPS back.")
            .when(|v| v("upscaler") == 1.0 && v("ray_reconstruction") > 0.0),
    }
    SMOOTHNESS("Smoothness and response") {
        "frame_generation" => row("Frame generation",
            "Adds in-between frames so movement looks smoother. Needs DLSS, FSR or XeSS upscaling. Controls react a \
             little slower, so use it only if you already get 40 FPS or more."),
        "frame_generator" => row("Frame generation type",
            "Makes the extra frames. DLSS works on RTX 40 and 50. RTX 20 and 30 need Unlock frame generation or \
             DLSS INT8 in the launcher. FSR and XeSS give 2x on NVIDIA and AMD. XeSS applies after a restart.")
            .when(|v| v("frame_generation") > 0.0),
        "reflex" => row("NVIDIA Reflex",
            "Makes the game react faster to your mouse and controller. Boost also keeps the graphics card running \
             fast, which uses more power."),
        "frame_warp" => row("Reflex Frame Warp",
            "Experimental. Moves each picture to match your latest aim, so it feels quicker. Needs an RTX card and \
             an upscaler. Of the frame generation types, only DLSS works with it."),
        "frame_pacing" => row("Smooth frame pacing",
            "Spaces frames evenly, so the game looks smoother below your FPS limit. Controls may react a little slower."),
    }
    DETAIL("Detail") {
        "texture_detail" => row("Texture quality",
            "How detailed surfaces look up close. Turn this down first if you run out of video memory. Each step \
             halves the texture size.")
            .reverse(),
        "texture_sharpness" => row("Texture sharpness",
            "Sharp keeps surfaces crisp while upscaling. Pick Soft if metal grilles or clothes seem to sparkle. \
             Applies after a restart.")
            .reverse(),
        "anisotropic_filtering" => row("16x anisotropic filtering",
            "Keeps roads, floors and walls clear when you look along them. Off uses the game's own lower setting. \
             Applies after a restart, which prepares some shaders again."),
        "full_reflections" => row("Full-detail reflections",
            "Makes reflections in water and glass clearer. Costs some FPS. Applies after a restart."),
        "draw_scale" => row("Draw distance",
            "How far away objects and grass stay detailed. Turn it down for more FPS. Below 100%, more small things \
             are hidden too.")
            .slider(),
        "crowd_density" => row("Pedestrian density",
            "How many people are on the streets. Fewer helps FPS in busy places.").slider(),
        "traffic_density" => row("Traffic density",
            "How many cars are around, moving or parked. Fewer helps FPS in busy places.").slider(),
    }
    EFFECTS("Effects") {
        "motion_blur" => row("Motion blur", "Smears the picture when things move fast."),
        "depth_of_field" => row("Depth of field", "Blurs things the camera isn't focused on, mostly in cutscenes."),
        "color_filter" => row("Colour filter",
            "Takes out some of the game's yellow tint. 0% changes nothing, 100% takes out the most.").slider(),
        "vignette" => row("Vignette", "Makes the corners of the screen darker."),
        "aim_vignette" => row("Aim and speed vignette", "Makes the corners darker while you aim or drive fast."),
        "dark_edges" => row("Dark screen edges",
            "Makes the edges of the picture darker. If they look blocky with this off, turn it back on."),
        "heat_haze" => row("Heat haze", "Wavy air above hot roads and engines."),
        "rain_fix" => row("Rain fix",
            "Brings back rain that goes missing while you roam freely. Missions and cutscenes keep their own rain."),
    }
    EXPERIMENTAL("Experimental") {
        "neural_rendering" => row("Neural Rendering",
            "DLSS 5 AI lighting for RTX cards. Very heavy on FPS and video memory. Needs Windows, an upscaler, and \
             the downloads on the launcher's System page."),
        "neural_rendering_scale" => row("Neural Rendering resolution",
            "Lower gives more FPS, with softer lighting detail. Your screen resolution stays the same.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_passes" => row("Neural Rendering passes",
            "How many times the AI goes over each picture. More costs FPS and video memory. Cards with 8 GB, or \
             little memory free, always use 1x.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_style" => row("Neural Rendering style",
            "Natural keeps the game's own colors. Standard and Cinematic add more contrast and darker shadows.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_strength" => row("Neural Rendering strength",
            "How much of the AI picture is mixed in. Lower keeps more of the game's own lighting.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_detail" => row("Neural Rendering detail",
            "How much fine surface detail the AI adds. Lower looks softer.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_local_tone" => row("Neural Rendering local tone",
            "How much extra contrast the AI adds in small areas. It starts at 0%.")
            .slider().when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_skin_detail" => row("Neural Rendering skin detail",
            "How much detail the AI adds to skin. Auto lets the AI model decide.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_auto_mask" => row("Neural Rendering auto mask",
            "Lets the AI find people and nearby things in the picture by itself. It starts on.")
            .when(|v| v("neural_rendering") > 0.0),
        "neural_rendering_preset" => row("Neural Rendering preset",
            "Which AI model to use. A is the main one, B is lighter and faster, and Auto lets the driver choose.")
            .when(|v| v("neural_rendering") > 0.0),
    }
    SCREEN("Screen") {
        "display_mode" => row("Display mode",
            "Fill the whole screen, or play in a window. Alt+Enter switches while you play."),
        "resolution" => row("Resolution",
            "How many pixels the game draws. It is fixed once the game starts, so change it in the launcher first."),
        "frame_rate" => row("Frame rate limit",
            "The most FPS the game aims for. A steady lower number feels smoother than a high one that jumps around."),
    }
    BACKGROUND("Switching windows") {
        "background_fps" => row("Background frame rate limit",
            "Leaves more of your PC to other programs while you are in another window."),
        "background_mute" => row("Mute in the background",
            "Turns the game sound off while you are in another window."),
        "sticky_keys_guard" => row("Block Sticky Keys pop-up",
            "Stops Windows asking about Sticky Keys when you press Shift five times in the game. \
             If you use Sticky Keys, they keep working."),
    }
    BRIGHTNESS("Brightness and HDR") {
        "gamma" => row("Gamma", "Makes the picture lighter or darker. Higher is darker.").slider().when(|v| v("hdr") == 0.0),
        "hdr" => row("HDR", "Brighter highlights on HDR screens. Turn HDR on in the Windows display settings first."),
        "hdr_peak_brightness" => row("Peak brightness",
            "How bright your screen can get. Set it too high and bright areas turn plain white.")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_brightness" => row("Picture brightness", "How bright the whole picture is in HDR.").slider().when(|v| v("hdr") > 0.0),
        "hdr_black_level" => row("Black level",
            "How dark the dark parts are. Raise it if you can't see into shadows.")
            .slider().when(|v| v("hdr") > 0.0),
        "hdr_paper_white" => row("HUD brightness", "How bright the HUD, the menus and these overlays are.")
            .slider().when(|v| v("hdr") > 0.0),
    }
    CAMERA("Camera") {
        "first_person" => row("First-person view",
            "See the game through your character's eyes, on foot and in vehicles. Needs game version 1.0.2.1."),
        "first_person_fov" => row("First-person field of view",
            "How much you can see around you. Higher shows more. Zoom still works.")
            .slider().when(|v| v("first_person") > 0.0),
    }
    OVERLAYS("Overlays") {
        "menu_key" => row("Settings menu key",
            "The key that opens the settings menu in the game. Reset puts it back to F10."),
        "first_person_key" => row("First-person key",
            "The key that switches to first person. Choose Off to use F7 for something else."),
        "perf_overlay" => row("Performance overlay",
            "Shows your FPS while you play. Simple is small, and Full adds more numbers."),
        "panel_scale" => row("Performance overlay size",
            "How big the performance overlay is. Large sizes shrink to fit your screen.").slider(),
        "panel_key" => row("Performance overlay key",
            "The key that switches the performance overlay between Off, Simple and Full. Choose Off for no key."),
        "panel_position" => row("Performance overlay position",
            "Which corner of the screen the performance overlay sits in."),
        "menu_scale" => row("Settings menu size",
            "How big this menu and its text are. It stays in the middle of the screen.").slider(),
        "overlay_opacity" => row("Overlay opacity",
            "Lower lets you see more of the game behind the overlay, this menu and messages. Text stays solid.").slider(),
        "perf_alerts" => row("Performance alerts",
            "Auto tells you when video memory, memory or shaders slow the game. Always shows what limits your FPS \
             at the top of the screen."),
    }
    CONTROLLER("Controller") {
        "left_stick_sensitivity" => row("Left stick sensitivity",
            "How strongly the left stick reacts. Below 100%, you move slower even with the stick pushed all the way.").slider(),
        "left_stick_curve" => row("Left stick response",
            "Quadratic makes small stick movements gentler, so it is easier to be precise."),
        "right_stick_sensitivity" => row("Right stick sensitivity",
            "How strongly the right stick reacts. Below 100%, the camera turns slower even with the stick pushed \
             all the way.").slider(),
        "right_stick_curve" => row("Right stick response",
            "Quadratic makes small stick movements gentler, so it is easier to be precise."),
    }
    RENDERING("Rendering") {
        "scaling_mode" => row("Render scale", "How large the game is drawn when upscaling is TAAU.")
            .slider().when(|v| v("upscaler") == 0.0),
        "taa" => row("Temporal anti-aliasing",
            "Smooths jagged edges by mixing several frames together. 0 turns it off."),
        "motion_blur_limit" => row("Motion blur limit", "How long the smears from motion blur can get.")
            .when(|v| v("motion_blur") > 0.0),
        "motion_blur_scale" => row("Motion blur strength", "How strong motion blur looks.")
            .when(|v| v("motion_blur") > 0.0),
        "frame_warp_reach" => row("Frame Warp reach",
            "How far Frame Warp may move the picture at once. Above 1.9° the screen edges can blur.")
            .when(|v| v("frame_warp") > 0.0),
        "sync_interval" => row("Sync interval",
            "How many screen refreshes each picture stays for. It only sets your FPS when the game's limit is zero."),
    }
    SHADOWS("Shadows and ray tracing") {
        "directional_shadow_quality" => row("Sun shadows", "How good the sun's shadows look."),
        "local_shadow_quality" => row("Local light shadows",
            "How good shadows from lamps and other nearby lights look."),
        "rt_directional_shadows" => row("Ray-traced sun shadows",
            "How good the sun's shadows look when ray tracing draws them."),
        "rt_local_shadows" => row("Ray-traced local shadows",
            "How good shadows from nearby lights look when ray tracing draws them."),
        "rt_lod_light_shadows" => row("Ray-traced distant lights",
            "Uses ray tracing for shadows from lights far away."),
        "rt_dynamic_shadows" => row("Ray-traced moving shadows",
            "Uses ray tracing for the shadows of things that move."),
        "bvh_quality" => row("Ray-tracing detail",
            "How detailed the hidden copy of the world is that ray tracing works with."),
        "directional_screen_space_shadow_quality" => row("On-screen sun shadows",
            "How good the sun's shadows are when worked out from what is on your screen."),
        "world_height_shadow_quality" => row("Terrain shadows",
            "How good shadows from hills and other land look."),
        "shadow_alpha_shadow_quality" => row("See-through shadows",
            "How good the shadows of see-through things look."),
        "shadow_alpha_tinted_shadows" => row("Tinted shadows",
            "Lets see-through things, such as colored glass, color their shadows."),
        "shadow_grass_shadows" => row("Grass shadows", "How good the shadows of grass look."),
        "shadow_long_shadows" => row("Long shadows", "Lets things cast long, stretched shadows."),
        "shadow_particle_shadows" => row("Particle shadows", "Lets smoke and other particles cast shadows."),
        "shadow_soft_shadows" => row("Soft shadows", "How good the soft edges of shadows look."),
    }
    LIGHTING("Lighting and fog") {
        "global_illumination_quality" => row("Global illumination",
            "How good light looks after it bounces off walls and floors."),
        "volumetrics_quality" => row("Fog and light shafts", "How good fog and beams of light look."),
        "lighting_quality" => row("Lighting", "How good the lighting looks overall."),
        "volumetrics_lighting_quality" => row("Fog lighting", "How good light looks inside fog."),
        "volumetrics_raymarch_resolution_unclamped" => row("Uncapped fog resolution",
            "Removes the limit on how finely light in fog is drawn."),
        "alpha_transmission" => row("Light through thin surfaces",
            "How good light looks when it shines through leaves, cloth and other thin things."),
        "subsurface_scatter_quality" => row("Light under the skin",
            "How good light looks when it sinks into skin."),
        "lens_flares_screen_res_div_exponent" => row("Lens flare resolution",
            "How finely lens flares are drawn, compared with your screen.").reverse(),
        "timecycle_quality" => row("Time of day", "How good the light looks as the day goes by."),
    }
    WATER("Water and reflections") {
        "water_quality" => row("Water", "How good water looks."),
        "reflection_quality" => row("Reflections", "How good reflections look."),
        "mirror_quality" => row("Mirrors", "How good mirrors look."),
        "water_lighting_quality" => row("Water lighting", "How good light looks on water."),
        "water_reflection_res_x" => row("Water reflection width", "How many pixels wide water reflections are."),
        "water_reflection_res_y" => row("Water reflection height", "How many pixels tall water reflections are."),
        "water_reflection_ssr" => row("On-screen reflections on water",
            "Draws water reflections from what is already on your screen."),
        "water_simulation_quality" => row("Water movement", "How well water moves."),
        "water_surface_wave_sim_quality" => row("Surface waves", "How good the waves on top of the water look."),
        "water_tessellation_quality" => row("Water surface detail",
            "How finely the surface of the water is shaped."),
        "ssro_sample_count" => row("Reflection and shading samples",
            "How many points on your screen the game checks for reflections and dark corners."),
    }
    TEXTURES("Textures and distance") {
        "grass_lod" => row("Grass distance", "How far away grass stays detailed.").slider(),
        "lod_scale" => row("Object distance", "How far away objects stay detailed.").slider(),
        "tex_lod_scale_global" => row("Texture distance", "How far away textures stay sharp.").slider(),
        "tex_lod_scale_mat_high" => row("High-detail material distance",
            "How far away textures stay sharp on high-detail materials.").slider(),
        "tex_lod_scale_mat_med" => row("Medium-detail material distance",
            "How far away textures stay sharp on medium-detail materials.").slider(),
        "tex_lod_scale_mat_low" => row("Low-detail material distance",
            "How far away textures stay sharp on low-detail materials.").slider(),
        "tex_lod_scale_buildings" => row("Building texture distance",
            "How far away textures stay sharp on buildings.").slider(),
        "tex_lod_scale_objects" => row("Object texture distance",
            "How far away textures stay sharp on objects.").slider(),
        "tex_lod_scale_hd" => row("Detailed model texture distance",
            "How far away textures stay sharp on high-detail models.").slider(),
        "tex_lod_scale_orphan_hd" => row("Standalone model texture distance",
            "How far away textures stay sharp on high-detail models that stand alone.").slider(),
        "tex_lod_scale_lod" => row("Distant model textures",
            "How far away textures stay sharp on distant models.").slider(),
        "tex_lod_scale_slod1" => row("Far model textures, level 1",
            "How far away textures stay sharp on far models, first level.").slider(),
        "tex_lod_scale_slod2" => row("Far model textures, level 2",
            "How far away textures stay sharp on far models, second level.").slider(),
        "tex_lod_scale_slod3" => row("Far model textures, level 3",
            "How far away textures stay sharp on far models, third level.").slider(),
        "tex_lod_scale_slod4" => row("Far model textures, level 4",
            "How far away textures stay sharp on far models, fourth level.").slider(),
        "texture_quality" => row("Engine texture quality",
            "The game is not known to use this, so it probably does nothing."),
        "texture_streaming_quality" => row("Texture streaming",
            "How good the textures are that load in as you move around."),
        "max_tex_upgrades_per_frame" => row("Texture upgrades per frame",
            "How many textures can turn sharper in a single frame."),
        "manual_mip_bias" => row("Texture detail bias",
            "Below zero makes textures sharper. Above zero makes them softer.").reverse(),
        "decoration_resolution_shift" => row("Decoration texture resolution",
            "How sharp tattoos and decals are, compared with full size.").reverse(),
        "small_cull_threshold" => row("Small object cutoff",
            "Things smaller than this are not drawn. Lower shows more of them.").reverse(),
        "imposter_quality" => row("Distant stand-ins", "How good the flat pictures look that replace far objects."),
        "sharpen_intensity" => row("Engine sharpening",
            "The game is not known to use this, so it probably does nothing.").slider(),
    }
    WORLD("World, vehicles and people") {
        "particle_quality" => row("Particles", "How good smoke, sparks and dust look."),
        "tree_quality" => row("Trees", "How good trees look."),
        "vehicle_hd_count" => row("High-detail vehicles", "How many vehicles can have full detail at once.").slider(),
        "vehicle_lod_bias" => row("Vehicle detail bias", "Makes the game pick more or less detail for vehicles."),
        "vehicle_max_texture_quality" => row("Vehicle texture limit", "The sharpest textures vehicles may use."),
        "damage_models_enabled" => row("Damage models", "Lets vehicles and objects look damaged."),
        "ped_max_texture_quality" => row("Character texture limit", "The sharpest textures people may use."),
        "ped_prop_max_texture_quality" => row("Accessory texture limit",
            "The sharpest textures people's accessories may use."),
        "weapon_max_texture_quality" => row("Weapon texture limit", "The sharpest textures weapons may use."),
        "hair_gpu_memory_budget" => row("Hair memory budget", "How much video memory is kept for hair."),
        "hair_simulation_quality" => row("Hair movement", "How well hair moves."),
        "fur_display_quality" => row("Fur", "How good fur looks."),
        "tree_tessellation_enabled" => row("Extra tree geometry", "Gives trees finer shapes."),
        "tessellation" => row("Surface detail", "How finely surfaces are shaped."),
        "pom_quality" => row("Surface depth", "How deep the bumps in flat surfaces look."),
        "decal_quality" => row("Decals", "How good marks on surfaces look."),
        "deepsurface_quality" => row("Snow, mud and sand",
            "How good ground looks that changes shape, such as snow, mud and sand."),
        "map_msaa" => row("Smooth map edges", "Smooths jagged lines on the map."),
        "vrs_enabled" => row("Variable-rate shading",
            "Lets the graphics card draw some parts of the picture in less detail than others."),
        "async_compute_enabled" => row("Asynchronous compute",
            "Lets the graphics card work on several jobs at once."),
        "transfer_queues_enabled" => row("Transfer queues",
            "Lets the game move data to the graphics card separately from other work."),
        "desired_fps" => row("Desired frame rate",
            "The game is not known to use this, so it probably does nothing."),
        "graphics_quality_preset" => row("Engine graphics preset",
            "The game is not known to use this, so it probably does nothing."),
    }
}

pub(super) fn words(key: &str) -> Words {
    if let Some(e) = entry(key) {
        return e.words;
    }
    match definitions().find(|s| s.key == key) {
        Some(s) => Words { label: s.label, about: s.about },
        None => Words { label: "", about: "" },
    }
}

pub(super) fn choice(key: &str, text: &'static str) -> Cow<'static, str> {
    Cow::Borrowed(match (key, text) {
        ("panel_key", "pageup") => "Page Up",
        ("controller_connection", "usb") => "USB",
        (key, _) if key.starts_with("controller_edge_") => return capital(text).into(),
        ("panel_key", "pagedown") => "Page Down",
        ("panel_key", "scrolllock") => "Scroll Lock",
        ("panel_key", "printscreen") => "Print Screen",
        ("panel_key" | "menu_key" | "first_person_key", name) => {
            let mut label = name.to_owned();
            label[..1].make_ascii_uppercase();
            return label.into();
        }
        ("panel_position", "top-left") => "Top left",
        ("panel_position", "top-right") => "Top right",
        ("panel_position", "bottom-left") => "Bottom left",
        ("panel_position", "bottom-right") => "Bottom right",
        ("upscaler", "off") => "TAAU",
        ("upscaler_sharpening", "1") => "1.0",
        ("texture_detail", "1 level down") => "Half",
        ("texture_detail", "2 levels down") => "Quarter",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", shift) => match shift {
            "0" => "Full",
            "1" => "Half",
            "2" => "Quarter",
            "3" => "1/8",
            "4" => "1/16",
            _ => shift,
        },
        ("controller_speaker", "on") => "Controller only",
        ("controller_speaker", "both") => "Controller and main output",
        ("resolution", _) => return text.replace('x', "×").into(),
        ("hdr_peak_brightness" | "hdr_paper_white", _) => return format!("{text} nits").into(),
        ("first_person_fov" | "frame_warp_reach", _) => return format!("{text}°").into(),
        (_, "dlss") => "DLSS",
        (_, "fsr") => "FSR",
        (_, "xess") => "XeSS",
        (_, "rcas") => "RCAS",
        (_, "cas") => "CAS",
        (_, "nis") => "NIS",
        (_, "off") => "Off",
        (_, "on") => "On",
        (_, "boost") => "Boost",
        (_, "simple") => "Simple",
        (_, "full") => "Full",
        ("texture_sharpness", "sharp") => "Sharp",
        ("texture_sharpness", "soft") => "Soft",
        (_, "native") => "Native",
        (_, "ultra quality") => "Ultra quality",
        (_, "quality") => "Quality",
        (_, "balanced") => "Balanced",
        (_, "performance") => "Performance",
        (_, "ultra performance") => "Ultra performance",
        (_, "borderless") => "Borderless",
        (_, "windowed") => "Windowed",
        ("neural_rendering_style", "natural") => "Natural",
        ("neural_rendering_style", "standard") => "Standard",
        ("neural_rendering_style", "cinematic") => "Cinematic",
        (_, "linear") => "Linear",
        (_, "quadratic") => "Quadratic",
        (_, "auto") => "Auto",
        (_, "always") => "Always",
        (_, "low") => "Low",
        (_, "medium") => "Medium",
        (_, "high") => "High",
        (_, "ultra") => "Ultra",
        (key, _) if key.starts_with("controller_") => return capital(text).into(),
        _ => text,
    })
}

/// One of the DualSense's options, whose words are its definition's.
fn ours(def: &Setting) -> bool {
    def.page == Page::Controller
}

/// Numbers to slide along, at most one ("off") among them not one.
fn numbers(choices: &[Choice]) -> bool {
    let numbers = choices.iter().filter(|c| c.text.trim_end_matches('%').parse::<f64>().is_ok()).count();
    numbers >= 5 && numbers + 1 >= choices.len()
}

pub(super) fn kind(def: &Setting) -> Kind {
    match def.choices {
        _ if def.key == "resolution" => Kind::Fixed,
        choices if ours(def) && numbers(choices) => Kind::Slider,
        [a, b] if (a.text, b.text) == ("off", "on") => Kind::Switch,
        _ => entry(def.key).map_or(Kind::Stepper, |e| e.kind),
    }
}

pub(super) fn order(def: &Setting) -> Vec<usize> {
    let mut indices: Vec<_> = (0..def.choices.len()).collect();
    // Identifiers follow launcher order, not numeric magnitude.
    if matches!(def.key, "neural_rendering_style" | "panel_key" | "menu_key" | "first_person_key") {
        return indices;
    }
    indices.sort_unstable_by(|&a, &b| def.choices[a].value.total_cmp(&def.choices[b].value));
    if entry(def.key).is_some_and(|e| e.descending) {
        indices.reverse();
    }
    // The game encodes full resolution as zero, before all the fractions.
    if def.key == "scaling_mode" {
        indices.rotate_left(1);
    }
    indices
}

pub(super) fn relevant(key: &str, value: &dyn Fn(&str) -> f64) -> bool {
    entry(key).is_none_or(|e| (e.visible)(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::controls;

    /// Every setting and control there is.
    fn all() -> Vec<Item> {
        let mut all: Vec<_> = definitions()
            .filter(|s| (!s.at_launch() && !s.ini_only()) || s.key == "resolution")
            .filter(|s| !s.key.starts_with("controller_remap_"))
            .map(|s| Item::Option(s.key))
            .collect();
        all.extend((0..PAD_ACTIONS.len() as u8).chain([RESET_BUTTONS]).map(Item::Pad));
        all.extend([
            Id::AimSensitivity, Id::StickSensitivity, Id::InvertY, Id::SprintMode, Id::KeyboardDriving,
            Id::VehicleAutoCenter, Id::GasRamp, Id::NativeActions, Id::AircraftBumperYaw, Id::AircraftTenkeyless,
            Id::WheelWeaponSwitch, Id::AutoPadLayout,
            Id::PromptStyle, Id::ResetDefaults,
        ].map(Item::Control));
        all.extend((0..mnk::CONTROLS.len()).map(|i| Item::Control(Id::Bind(i))));
        all
    }

    #[test]
    fn every_setting_and_control_appears_once_with_short_distinct_copy() {
        let mut expected = all();
        for tab in Tab::ALL {
            let mut in_tab = std::collections::HashSet::new();
            for group in groups(tab) {
                // Look behind, say, is a row on foot and one in each vehicle.
                let mut in_group = std::collections::HashSet::new();
                for &item in group.items {
                    let at = expected.iter().position(|&i| i == item)
                        .unwrap_or_else(|| panic!("unknown or repeated row {item:?} in {tab:?}"));
                    expected.swap_remove(at);
                    let (label, about) = match item {
                        Item::Option(key) => {
                            let w = words(key);
                            (w.label, w.about)
                        }
                        Item::Control(id) => controls::words(id),
                        Item::Pad(at) => {
                            let w = pad_words(at);
                            (w.label, w.about)
                        }
                    };
                    assert!((1..=34).contains(&label.chars().count()), "{tab:?}: {label}");
                    assert!((1..=200).contains(&about.chars().count()), "{label}: {about}");
                    let first = if matches!(item, Item::Pad(_)) { in_group.insert(label) } else { in_tab.insert(label) };
                    assert!(first, "duplicate {label} in {tab:?}: {}", group.title);
                }
            }
        }
        assert!(expected.is_empty(), "missing rows: {expected:?}");
    }

    /// One of the Controller tab's: what a button presses, or a DualSense
    /// Edge's back button.
    fn buttons(def: &Setting) -> bool {
        def.key.starts_with("controller_remap_") || def.key.starts_with("controller_edge_")
    }

    /// All the DualSense's settings are in the DualSense tab, after the
    /// Controller tab, and only there.
    #[test]
    fn the_dualsense_tab_holds_the_controller_settings() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::DualSense).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::Controller);
        let items: Vec<Item> = groups(Tab::DualSense).iter().flat_map(|g| g.items).copied().collect();
        let pads: Vec<&Setting> = definitions().filter(|d| d.page == Page::Controller && !buttons(d)).collect();
        assert_eq!(pads.len(), items.len());
        for def in pads {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
        }
        assert_eq!(groups(Tab::DualSense).iter().map(|g| g.title).collect::<Vec<_>>(), ["Controller", "Sound and light", "Touchpad"]);
    }

    /// What a PS4 controller has too says so, and nothing else does: read from
    /// the code that uses each. It has no adaptive triggers, speaker route or
    /// haptics here.
    #[test]
    fn the_settings_a_ps4_controller_can_use_say_so() {
        for def in definitions().filter(|d| d.page == Page::Controller && !buttons(d)) {
            let there = def.key == "controller_connection"
                || ["controller_light_bar", "controller_touchpad", "controller_swipe_"].iter().any(|start| def.key.starts_with(start));
            assert_eq!(def.about.contains("PS4"), there, "{}: {}", def.key, def.about);
        }
    }

    /// The Controller tab has every action and the Edge's buttons, after the key
    /// bindings: each action once in its set, and every set has some.
    #[test]
    fn the_controller_tab_holds_every_action_and_the_edges_buttons() {
        let at = Tab::ALL.iter().position(|&t| t == Tab::Controller).unwrap();
        assert_eq!(Tab::ALL[at - 1], Tab::KeyBindings);
        let items: Vec<Item> = groups(Tab::Controller).iter().flat_map(|g| g.items).copied().collect();
        let actions: Vec<Item> = items.iter().copied().filter(|i| matches!(i, Item::Pad(at) if *at != RESET_BUTTONS)).collect();
        assert_eq!(actions, (0..PAD_ACTIONS.len() as u8).map(Item::Pad).collect::<Vec<_>>());
        assert_eq!(items.last(), Some(&Item::Pad(RESET_BUTTONS)));
        let (buttons, edge): (Vec<&Setting>, Vec<&Setting>) = definitions()
            .filter(|d| d.page == larp_game::settings::Page::Controller && buttons(d))
            .partition(|d| d.key.starts_with("controller_remap_"));
        assert_eq!(buttons.len(), 16 * Set::ALL.len());
        assert_eq!(edge.len(), 4);
        for def in edge {
            assert!(items.contains(&Item::Option(def.key)), "{}", def.key);
            assert_eq!(kind(def), Kind::Stepper, "{}", def.key);
        }
        for set in Set::ALL {
            assert!(PAD_ACTIONS.iter().any(|a| a.set == Some(set)), "{set:?}");
        }
        for (at, a) in PAD_ACTIONS.iter().enumerate() {
            assert!(a.button < 16);
            let twice = PAD_ACTIONS[..at].iter().any(|b| b.set == a.set && b.button == a.button);
            assert_eq!(twice, a.words.label == "Swim faster", "{}", a.words.label);
        }
        // "Aircraft bumper yaw" moves an aircraft's yaw and fire, nothing else.
        let moved: Vec<_> = PAD_ACTIONS.iter().map(|a| (a, a.with_bumper_yaw()))
            .filter(|(a, b)| a.button != b.button).map(|(a, b)| (a.set, a.words.label, b.button)).collect();
        let fly = Some(Set::Fly);
        assert_eq!(moved, [(fly, "Yaw left", 4), (fly, "Yaw right", 5), (fly, "Fire", 0)]);
        assert_eq!(groups(Tab::Controller).iter().map(|g| g.title).collect::<Vec<_>>(),
            ["On foot", "Combat", "Driving", "Flying", "Boats and swimming", "Phone and menus", "DualSense Edge", "Defaults"]);
        assert_eq!(choice("controller_speaker", "on"), "Controller only");
        assert_eq!(choice("controller_speaker", "both"), "Controller and main output");
        assert_eq!(choice("controller_speaker", "off"), "Off");
        assert_eq!(choice("controller_edge_left_fn", "d-pad up"), "D-pad up");
        assert_eq!(choice("controller_edge_left_fn", "off"), "Off");
    }

    #[test]
    fn controls_match_the_actual_ranges() {
        for def in definitions() {
            if let [off, on] = def.choices && (off.text, on.text) == ("off", "on") {
                assert_eq!(kind(def), Kind::Switch, "{}", def.key);
            } else if def.choices.iter().all(|c| c.text.ends_with('%')) {
                assert_eq!(kind(def), Kind::Slider, "{}", def.key);
            }
        }
        let control = |key: &str| kind(definitions().find(|s| s.key == key).unwrap());
        assert_eq!(control("resolution"), Kind::Fixed);
        assert_eq!(control("rt_directional_shadows"), Kind::Stepper);
        assert_eq!(control("first_person_fov"), Kind::Slider);
        assert_eq!(choice("upscaler", "off"), "TAAU");
        assert_eq!(choice("hdr_paper_white", "150"), "150 nits");
        assert_eq!(choice("first_person_fov", "90"), "90°");
    }

    #[test]
    fn all_choices_are_reachable_and_right_increases_detail() {
        for def in definitions() {
            let mut indices = order(def);
            indices.sort_unstable();
            assert_eq!(indices, (0..def.choices.len()).collect::<Vec<_>>(), "{}", def.key);
        }
        let steps = |key: &str| {
            let def = definitions().find(|s| s.key == key).unwrap();
            order(def).into_iter().map(|i| choice(key, def.choices[i].text)).collect::<Vec<_>>()
        };
        assert_eq!(steps("texture_detail"), ["Quarter", "Half", "Full"]);
        assert_eq!(steps("texture_sharpness"), ["Off", "Soft", "Sharp"]);
        assert_eq!(steps("upscaler_mode"), [
            "Ultra performance", "Performance", "Balanced", "Quality", "Ultra quality", "Native",
        ]);
        assert_eq!(steps("neural_rendering_scale"), ["25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_passes"), ["1x", "2x", "3x"]);
        assert_eq!(steps("neural_rendering_style"), ["Natural", "Standard", "Cinematic"]);
        assert_eq!(steps("neural_rendering_strength"), ["20%", "40%", "60%", "80%", "100%"]);
        assert_eq!(steps("neural_rendering_skin_detail"), ["Auto", "0%", "25%", "50%", "75%", "100%"]);
        assert_eq!(steps("neural_rendering_auto_mask"), ["Off", "On"]);
        assert_eq!(steps("panel_key"), [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F11", "F12", "Insert",
            "Home", "End", "Page Up", "Page Down", "Pause", "Scroll Lock", "Print Screen", "Off",
        ]);
        assert_eq!(steps("perf_alerts"), ["Off", "Auto", "Always"]);
        assert_eq!(steps("display_mode"), ["Windowed", "Borderless"]);
        let scales = steps("scaling_mode");
        assert_eq!(scales[0], "1/2");
        assert_eq!(scales.last().unwrap(), "1/1");
    }

    #[test]
    fn visibility_follows_effective_values() {
        for def in definitions().filter(|d| d.key.starts_with("neural_rendering_")) {
            assert!(!relevant(def.key, &|_| 0.0), "{}", def.key);
            assert!(relevant(def.key, &|key| if key == "neural_rendering" { 1.0 } else { 0.0 }), "{}", def.key);
        }
        for (key, parent, shown_when_on) in [
            ("upscaler_mode", "upscaler", true),
            ("upscaler_sharpening", "upscaler", true),
            ("scaling_mode", "upscaler", false),
            ("frame_generator", "frame_generation", true),
            ("gamma", "hdr", false),
            ("hdr_peak_brightness", "hdr", true),
            ("hdr_brightness", "hdr", true),
            ("hdr_black_level", "hdr", true),
            ("hdr_paper_white", "hdr", true),
            ("first_person_fov", "first_person", true),
            ("motion_blur_limit", "motion_blur", true),
            ("motion_blur_scale", "motion_blur", true),
            ("frame_warp_reach", "frame_warp", true),
        ] {
            for value in [0.0, 1.0] {
                let shown = relevant(key, &|read| {
                    assert_eq!(read, parent, "{key}");
                    value
                });
                assert_eq!(shown, (value > 0.0) == shown_when_on, "{key} with {parent} = {value}");
            }
        }
        // Only DLSS has Ray Reconstruction, so other cards never see it.
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for reconstruction in [0.0, 1.0] {
                let shown = relevant("raw_reflections", &|key| match key {
                    "upscaler" => upscaler,
                    "ray_reconstruction" => reconstruction,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler == 1.0 && reconstruction == 1.0);
            }
        }
        for upscaler in [0.0, 1.0, 2.0, 3.0] {
            for strength in [0.0, 0.1] {
                let shown = relevant("upscaler_sharpener", &|key| match key {
                    "upscaler" => upscaler,
                    "upscaler_sharpening" => strength,
                    _ => panic!("unexpected dependency {key}"),
                });
                assert_eq!(shown, upscaler > 0.0 && strength > 0.0);
            }
        }
    }
}
