import type { Definition, Hardware, LaunchOptions, PathCheckState, Paths, ProcessKind, SettingsTab } from './types'

const requiredPaths: Record<ProcessKind, (keyof Paths)[]> = {
  play: ['gameDir', 'larpExe', 'dataDir', 'cacheDir'],
  shaders: ['gameDir', 'larpExe', 'cacheDir'],
  profile: ['larpExe'],
}

export function pathsReady(kind: ProcessKind, states: Record<keyof Paths, PathCheckState>): boolean {
  return requiredPaths[kind].every(key => states[key].state === 'ok')
}

export interface PathFieldMeta {
  key: keyof Paths
  label: string
  shortLabel: string
  optional?: boolean
  advanced?: boolean
  ext?: string
  help: string
}

export const pathFields: PathFieldMeta[] = [
  {
    key: 'gameDir',
    label: 'Game Folder',
    shortLabel: 'Game',
    help: 'Folder containing game_scarlett_master.exe',
  },
  {
    key: 'larpExe',
    label: 'Cider core',
    shortLabel: 'Cider core',
    ext: 'exe',
    help: 'Path to the Cider core',
  },
  {
    key: 'dataDir',
    label: 'Data Directory',
    shortLabel: 'Data',
    help: 'Where your saves and settings.ini are kept',
  },
  {
    key: 'cacheDir',
    label: 'Shader Cache Directory',
    shortLabel: 'Cache',
    help: 'Where prepared shaders are kept',
  },
  {
    key: 'bindings',
    label: 'Mouse & Keyboard Bindings',
    shortLabel: 'Bindings',
    optional: true,
    ext: 'ini',
    help: 'Your own bindings.ini, if you have one',
  },
  {
    key: 'shaderReplace',
    label: 'Shader Replacements Folder',
    shortLabel: 'Shaders',
    optional: true,
    advanced: true,
    help: 'Only for shader mods. Leave it empty to play as normal.',
  },
]

export type LaunchControlType = 'segmented' | 'select' | 'toggle' | 'integer' | 'decimal' | 'dll'

export interface LaunchFieldMeta {
  key: keyof LaunchOptions
  label: string
  description: string
  control: LaunchControlType
  choices?: [string, string][]
  placeholder?: string
  unit?: string
  min?: number
  max?: number
}

const pairChoices = (...values: string[]): [string, string][] => values.map(v => [v, v])

export const launchFields: LaunchFieldMeta[] = [
  {
    key: 'console',
    label: 'Console profile',
    description: 'Series S uses the least video memory. Series X looks better. PS5 Pro looks best but needs 12 GB or more.',
    control: 'segmented',
    choices: [
      ['series-s', 'Series S'],
      ['series-x', 'Series X'],
      ['ps5-pro', 'PS5 Pro'],
    ],
  },
  {
    key: 'useMfgUnlocker',
    label: 'Frame generation unlocker',
    description: 'Lets RTX 20/30 cards use DLSS Frame Generation while DLSS INT8 is off, and RTX 40 cards use 3×/4×. You don’t need it for 2× on RTX 40, or for any RTX 50 card.',
    control: 'toggle',
  },
  {
    key: 'hidePipelineBanner',
    label: 'Hide shader progress',
    description: 'Hides the bar that shows shaders being prepared.',
    control: 'toggle',
  },
  {
    key: 'dsInput',
    label: 'PlayStation input',
    description: 'How the game reads your PlayStation controller. Auto suits most. Try SDL if yours isn’t found.',
    control: 'select',
    choices: [
      ['auto', 'Auto'],
      ['native', 'Native input'],
      ['sdl', 'SDL'],
    ],
  },
  {
    key: 'dsTriggers',
    label: 'DualSense Adaptive Triggers',
    description: '',
    control: 'toggle',
  },
  {
    key: 'dsTriggerStrength',
    label: 'Trigger Strength',
    description: 'How hard the triggers push back against your fingers.',
    control: 'select',
    choices: [
      ['strong', 'Strong (PS5)'],
      ['medium', 'Medium'],
      ['weak', 'Weak'],
      ['off', 'Off'],
    ],
  },
  {
    key: 'dsLightbar',
    label: 'Light Bar',
    description: '',
    control: 'select',
    choices: [
      ['dynamic', 'Dynamic (game)'],
      ['off', 'Off'],
      ['blue', 'Blue'],
      ['red', 'Red'],
      ['amber', 'Amber'],
      ['magenta', 'Magenta'],
      ['white', 'White'],
    ],
  },
  {
    key: 'dsHaptics',
    label: 'DualSense Haptics (USB)',
    description: 'Finer, more detailed DualSense vibration. Needs a USB cable.',
    control: 'toggle',
  },
  {
    key: 'ultrawide',
    label: 'Ultrawide options (uw-options.ini)',
    description: 'For very wide screens. Uses your screen’s own size and what you set in uw-options.ini. Works when Resolution is Auto.',
    control: 'toggle',
  },
  {
    key: 'noLetterbox',
    label: 'Remove letterboxing',
    description: '',
    control: 'toggle',
  },
  {
    key: 'allowTearing',
    label: 'Allow tearing',
    description: 'With VSync off, shows each frame the moment it is ready, so controls feel quickest. G-SYNC and FreeSync need this.',
    control: 'toggle',
  },
  {
    key: 'vsync',
    label: 'VSync',
    description: 'Stops the picture from tearing in two when you move. Controls react a little slower.',
    control: 'toggle',
  },
  {
    key: 'gameLanguage',
    label: 'Game Language',
    description: '',
    control: 'select',
    choices: [
      ['auto', 'System Default'],
      ['en-US', 'English'],
      ['fr-FR', 'Français'],
      ['de-DE', 'Deutsch'],
      ['it-IT', 'Italiano'],
      ['es-ES', 'Español (España)'],
      ['es-MX', 'Español (Latinoamérica)'],
      ['pt-BR', 'Português (Brasil)'],
      ['pt-PT', 'Português (Portugal)'],
      ['ru-RU', 'Русский'],
      ['pl-PL', 'Polski'],
      ['ko-KR', '한국어'],
      ['zh-CN', '简体中文'],
      ['zh-TW', '繁體中文'],
    ],
  },
  {
    key: 'autoRuntimes',
    label: 'Install runtimes automatically',
    description: 'Before you play, gets the extra files your graphics card and settings need, such as DLSS or FSR Frame Generation.',
    control: 'toggle',
  },
  {
    key: 'autoMinimize',
    label: 'Minimize Launcher While Playing',
    description: 'What the launcher does while you play. It comes back when you quit the game.',
    control: 'toggle',
  },
  {
    key: 'gameDisplay',
    label: 'Game display',
    description: 'Which screen the game opens on. If that screen is unplugged, your main one is used.',
    control: 'select',
    // The connected displays follow (gameDisplayOptions).
    choices: [['last', 'Last used'], ['primary', 'Primary display']],
  },
  {
    key: 'skipIntro',
    label: 'Skip Intro Movies',
    description: '',
    control: 'toggle',
  },
  {
    key: 'steadierSound',
    label: 'Steadier sound',
    description: 'Can help if the sound crackles. Prepares sound up to 150 ms early. Your own custom sound settings come first.',
    control: 'toggle',
  },
  {
    key: 'weatherFix',
    label: 'Dynamic Weather Fix (Experimental)',
    description: 'Try this if the weather gets stuck. Turn it off for the hurricane mission, or the mission may not move on.',
    control: 'toggle',
  },
  {
    key: 'rainFix',
    label: 'Rain Fix (Experimental)',
    description: 'Brings back rain that goes missing while you roam freely. Missions keep their own weather. You can also change this in the F10 menu.',
    control: 'toggle',
  },
  {
    key: 'asyncCompute',
    label: 'Async Compute Queue',
    description: 'Lets the graphics card do several jobs at once for more FPS. Turn it off if your graphics driver crashes.',
    control: 'toggle',
  },
  {
    key: 'prepareMode',
    label: 'Shader preparation',
    description: 'How many shaders are made ready before the game starts. Full stutters least. Fast starts sooner but stutters more.',
    control: 'select',
    choices: [['full', 'Full'], ['balanced', 'Balanced'], ['fast', 'Fast']],
  },
  {
    key: 'gpuCrashDiagnostics',
    label: 'GPU crash details',
    description: 'Saves more detail for crash reports. Costs a little FPS.',
    control: 'toggle',
  },
  {
    key: 'gpuCrashAuto',
    label: 'Save crash details after a graphics error',
    description: 'If the graphics crash, the next few starts save a little extra detail. It stops after three starts without a crash.',
    control: 'toggle',
  },
  {
    key: 'lazyPipelines',
    label: 'Lazy Pipeline Compilation',
    description: 'Starts the game sooner, but each new place stutters the first time you go there.',
    control: 'toggle',
  },
  {
    key: 'missingFirst',
    label: 'Load missing objects first',
    description: 'In new areas, prepares objects you cannot see yet before extra versions of ones already on screen. Tested on a recorded session, not yet in the game.',
    control: 'toggle',
  },
  {
    key: 'farPlants',
    label: 'Steadier distant plants',
    description: 'Stops small groups of far trees and plants from vanishing for a moment. A few shaders are prepared again after you switch it.',
    control: 'toggle',
  },
  {
    key: 'steadyLight',
    label: 'Cleaner light behind movement',
    description: 'Removes the dark, speckled trail behind people and cars. Uses a little more of the graphics card.',
    control: 'toggle',
  },
  {
    key: 'firstSpeed',
    label: 'Cleaner shadows on still objects',
    description: 'Stops ray-traced sun shadows of fences and other still objects from breaking into dots while the camera moves.',
    control: 'toggle',
  },
  {
    key: 'waterOrder',
    label: 'Steadier water ripples',
    description: 'Stops foam and ripples on small areas of water from flickering.',
    control: 'toggle',
  },
  {
    key: 'phoneExposure',
    label: 'Steady brightness with the phone',
    description: 'Stops the picture from jumping brighter or darker when the phone comes up or goes away.',
    control: 'toggle',
  },
  {
    key: 'waterGlass',
    label: 'Clear glass underwater',
    description: 'Shows what is behind windows and other glass underwater instead of black.',
    control: 'toggle',
  },
  {
    key: 'subrenderWorkers',
    label: 'Rendering threads',
    description: 'How many processor threads get frames ready for the graphics card. Leave it on Auto unless you are testing.',
    control: 'select',
    choices: [['0', 'Auto'], ...pairChoices('5', '6', '7', '8')],
  },
  {
    key: 'dlssPreset',
    label: 'DLSS SR preset',
    description: 'Which DLSS AI model draws the picture. Some look sharper, others steadier. Leave it on Auto if unsure.',
    control: 'select',
    choices: [
      ['default', 'Auto'],
      ['M', 'M · Transformer Gen 2'],
      ['L', 'L · Transformer Gen 2'],
      ['K', 'K · Transformer Gen 1'],
      ['J', 'J · Transformer Gen 1'],
    ],
  },
  {
    key: 'rrPreset',
    label: 'DLSS RR preset',
    description: 'Which AI model Ray Reconstruction uses in place of the normal DLSS one. Auto tries F, then E on older drivers.',
    control: 'select',
    choices: [
      ['auto', 'Auto'],
      ['F', 'F · Transformer Gen 2'],
      ['E', 'E · Transformer Gen 1'],
      ['D', 'D · Transformer Gen 1'],
      ['default', 'NVIDIA default'],
    ],
  },
  {
    key: 'dlssInt8',
    label: 'DLSS INT8 Acceleration (RTX 20/30)',
    description: 'Makes DLSS faster on RTX 20 and 30 cards, and lets them use DLSS Frame Generation without the unlocker. Performance is faster still but looks slightly worse.',
    control: 'select',
    choices: [
      ['off', 'Off (Stock FP16)'],
      ['auto-precision', 'Auto · Precision (INT8)'],
      ['auto-performance', 'Auto · Performance (INT8 2:4)'],
      ['m-int8', 'Preset M · Precision (INT8)'],
      ['m-perf', 'Preset M · Performance (INT8 2:4)'],
      ['l-int8', 'Preset L · Precision (INT8)'],
      ['l-perf', 'Preset L · Performance (INT8 2:4)'],
    ],
  },
  {
    key: 'mipBias',
    label: 'Texture Mip Bias',
    description: 'Below zero makes far textures sharper. Try -0.5 to -1.0. Too low and they sparkle.',
    control: 'decimal',
    placeholder: 'Default (off)',
  },
  {
    key: 'streamBudget',
    label: 'Stream Budget',
    description: 'The most video memory for loading textures, in MB. For 4 GB, type 4096. The lowest is 512. Leave it empty for the best picture.',
    control: 'integer',
    min: 512,
    placeholder: 'Default',
    unit: 'MB',
  },
  {
    key: 'cardBudget',
    label: 'VRAM limit',
    description: 'The most video memory the game may use, in MB. For 8 GB, type 8192. The lowest is 512. Leave it empty for Default.',
    control: 'integer',
    min: 512,
    placeholder: 'Default',
    unit: 'MB',
  },
  {
    key: 'keptMipsMb',
    label: 'Texture cache',
    description: 'Extra video memory kept for textures. Leave it empty for Auto.',
    control: 'integer',
    min: 1,
    placeholder: 'Auto',
    unit: 'MiB',
  },
  {
    key: 'dstorageCacheGb',
    label: 'DirectStorage Cache Cap',
    description: '',
    control: 'integer',
    min: 0,
    placeholder: '16',
    unit: 'GB',
  },
  {
    key: 'mfgUnlocker',
    label: 'Custom MFG-Unlocker DLL',
    description: 'Leave it empty to use the file that comes with Cider.',
    control: 'dll',
  },
  {
    key: 'ultimateEdition',
    label: 'Ultimate Edition',
    description: 'Switch this on if you own this edition.',
    control: 'toggle',
  },
  {
    key: 'viceCityPack',
    label: 'Vice City Pack',
    description: 'Switch this on if you own this pack.',
    control: 'toggle',
  },
]

export const settingsTabs: { id: SettingsTab; label: string }[] = [
  { id: 'graphics', label: 'Graphics' },
  { id: 'display', label: 'Display' },
  { id: 'controls', label: 'Controls' },
  { id: 'game', label: 'Game' },
  { id: 'launcher', label: 'Launcher' },
  { id: 'advanced', label: 'Advanced' },
  { id: 'trials', label: 'Experimental' },
]

export interface KeybindActionMeta {
  key: string
  label: string
  pad: string
  description: string
}

export interface KeybindGroupMeta {
  title: string
  collapsible?: boolean
  actions: KeybindActionMeta[]
}

export const sprintModeOptions: SegmentedOption[] = [
  { value: 'tap', label: 'Tap A' },
  { value: 'holda', label: 'Hold A' },
  { value: 'click', label: 'Click LS' },
  { value: 'hold', label: 'Hold LS' },
]

export const promptStyleOptions: SegmentedOption[] = [
  { value: 'auto', label: 'Auto (PC)' },
  { value: 'keys', label: 'PC Keys' },
  { value: 'xbox', label: 'Xbox' },
  { value: 'playstation', label: 'PlayStation' },
]

export const autoCenterOptions: SegmentedOption[] = [
  { value: 'auto', label: 'Auto (1.5s)' },
  { value: 'off', label: 'Off' },
  { value: 'on', label: 'Stock' },
]

/** Keyboard gas ramp, in milliseconds. `0` keeps full throttle the moment W is pressed. */
export const gasRampOptions: SegmentedOption[] = [
  { value: '0', label: 'Off' },
  { value: '300', label: '300 ms' },
  { value: '500', label: '500 ms' },
  { value: '700', label: '700 ms' },
  { value: '1000', label: '1000 ms' },
  { value: '1500', label: '1500 ms' },
]

/** The step the launcher and F10 mark as recommended. The default stays off. */
export const recommendedGasRamp = '700'

/** The gas ramp choices with the recommended one marked, in the player's language. */
export function gasRampChoices(recommendedLabel: string): SegmentedOption[] {
  return gasRampOptions.map(option =>
    option.value === recommendedGasRamp ? { ...option, label: `${option.label} · ${recommendedLabel}` } : option)
}

/** The option closest to a saved `GasRiseMs`, so a hand-edited value still shows a selection. */
export function nearestGasRamp(ms: number): string {
  if (!ms) return '0'
  let best = gasRampOptions[1]
  for (const option of gasRampOptions.slice(2)) {
    if (Math.abs(Number(option.value) - ms) < Math.abs(Number(best.value) - ms)) best = option
  }
  return best.value
}

// This changes how on-foot bindings are interpreted. It has no key capture.
export const autoPadLayoutControl = {
  key: 'autoPadLayout',
  label: 'Match controller layout',
  description: 'Keeps your keys matched to the controller layout you pick in the game.',
} as const

export const keybindGroups: KeybindGroupMeta[] = [
  {
    title: 'Extra PC keys',
    actions: [
      { key: 'Headlights', label: 'Headlights', pad: 'PC key', description: 'Switches the headlights without making you duck. Normally H.' },
      { key: 'QuickThrow', label: 'Quick throw / Detonate', pad: 'PC key', description: 'Throws what you are holding while you aim, and sets off explosives. Normally G.' },
      { key: 'SwitchShoulder', label: 'Switch shoulder', pad: 'PC key', description: 'Moves the camera to your other shoulder while you aim, without a jump. Normally X.' },
      { key: 'Dive', label: 'Dive underwater', pad: 'PC key', description: 'Takes you under while you swim. Normally Ctrl.' },
      { key: 'VehicleAim', label: 'Aim from vehicle', pad: 'PC key', description: 'Aims from cars and boats without braking or opening the weapon wheel. Normally the right mouse button.' },
      { key: 'Focus', label: 'Focus / Special ability', pad: 'LS+RS', description: 'Uses your special ability with one key. Normally CapsLock or Mouse4.' },
    ],
  },
  {
    title: 'Vehicles and aircraft',
    actions: [
      { key: 'Horn', label: 'Horn', pad: 'LS', description: '' },
      { key: 'Handbrake', label: 'Handbrake', pad: 'Car A', description: 'Pulls the handbrake in cars. On foot and in boats, Space still jumps.' },
      { key: 'AircraftYawLeft', label: 'Aircraft yaw left', pad: 'Air X', description: 'Turns a plane, helicopter or blimp to the left. Normally Q.' },
      { key: 'AircraftYawRight', label: 'Aircraft yaw right', pad: 'Air B', description: 'Turns a plane, helicopter or blimp to the right. Normally E.' },
      { key: 'AircraftRollLeft', label: 'Aircraft Roll Left', pad: 'LS Left', description: 'Tilts the aircraft to the left. Set both roll keys to use them in place of the movement keys while you fly.' },
      { key: 'AircraftRollRight', label: 'Aircraft Roll Right', pad: 'LS Right', description: 'Tilts the aircraft to the right. Without a key here, the movement keys do it. Walking and driving stay the same.' },
      { key: 'AircraftFire', label: 'Aircraft Fire Override', pad: 'Air RB', description: 'Shoots while you fly, whatever the turn keys are doing. With None, the normal fire key is used.' },
      { key: 'AircraftPitchForward', label: 'Aircraft pitch forward', pad: 'LS Up', description: 'Points the nose down. Set both pitch keys, and forward and back control the power.' },
      { key: 'AircraftPitchBack', label: 'Aircraft pitch back', pad: 'LS Down', description: 'Points the nose up. Clear either pitch key, and forward and back tilt the nose again.' },
      { key: 'AircraftGear', label: 'Landing gear', pad: 'LS', description: 'Puts the wheels up or down while you fly. It beats Quick throw on the same key.' },
    ],
  },
  {
    title: 'Movement and sprint',
    actions: [
      { key: 'MoveUp', label: 'Move forward / Accelerate', pad: 'LS Up', description: '' },
      { key: 'MoveDown', label: 'Move backward / Brake', pad: 'LS Down', description: '' },
      { key: 'MoveLeft', label: 'Move left / Steer left', pad: 'LS Left', description: '' },
      { key: 'MoveRight', label: 'Move right / Steer right', pad: 'LS Right', description: '' },
      { key: 'Sprint', label: 'Auto-sprint (optional)', pad: 'Sprint', description: '' },
    ],
  },
  {
    title: 'Combat and actions',
    actions: [
      { key: 'RT', label: 'Fire / Attack', pad: 'RT', description: 'Shoots, or speeds up. Hold O (+ 9/0) to press the trigger only part of the way.' },
      { key: 'LT', label: 'Aim / Brake', pad: 'LT', description: 'Aims, or slows down. Hold U (+ 7/8) to press the trigger only part of the way.' },
      { key: 'A', label: 'Run / Sprint / Confirm', pad: 'A', description: 'Shift runs. Enter says yes in menus.' },
      { key: 'B', label: 'Reload / Cancel / Melee', pad: 'B', description: '' },
      { key: 'X', label: 'Jump / Climb / Boat jump', pad: 'X', description: '' },
      { key: 'Y', label: 'Enter / Exit vehicle', pad: 'Y', description: '' },
      { key: 'LB', label: 'Weapon wheel', pad: 'LB', description: 'Hold Tab, then choose a weapon with the mouse. Scroll to change items.' },
      { key: 'RB', label: 'Take cover / Fire from vehicle', pad: 'RB', description: '' },
      { key: 'LS', label: 'Crouch / Gear', pad: 'LS', description: 'While you drive, Ctrl and Shift only lean.' },
      { key: 'RS', label: 'Look behind', pad: 'RS', description: 'Shows what is behind you, on foot and in vehicles. Normally C or the middle mouse button.' },
    ],
  },
  {
    title: 'Phone and menus',
    actions: [
      { key: 'Menu', label: 'Pause menu', pad: 'Menu', description: '' },
      { key: 'View', label: 'Map / View', pad: 'View', description: 'Shows the map. To change the camera, hold D-Pad Down and press Space.' },
      { key: 'DpadUp', label: 'D-Pad Up / Phone', pad: 'D-Up', description: 'Takes out your phone, or goes up in menus.' },
      { key: 'DpadDown', label: 'D-Pad Down', pad: 'D-Down', description: 'Hold it to open quick navigation. Press Space at the same time to change the camera.' },
      { key: 'DpadLeft', label: 'D-Pad Left', pad: 'D-Left', description: 'Does what the game shows for left on the D-pad, or changes the radio.' },
      { key: 'DpadRight', label: 'Interact / D-Pad Right', pad: 'D-Right', description: 'Uses what is near you, opens the partner menu, or switches the headlights. Normally E or Right.' },
    ],
  },
  {
    title: 'Minigame right stick controls',
    collapsible: true,
    actions: [
      { key: 'RightStickMouse', label: 'Hold for Mouse Right-Stick', pad: '360\u00b0 RS', description: 'Hold it to use the mouse as the right stick in minigames.' },
      { key: 'LookUp', label: 'Right stick up', pad: 'RS Up', description: 'Pushes the right stick up from the keyboard. Normally I.' },
      { key: 'LookDown', label: 'Right stick down', pad: 'RS Down', description: 'Pushes the right stick down from the keyboard. Normally K.' },
      { key: 'LookLeft', label: 'Right stick left', pad: 'RS Left', description: 'Pushes the right stick left from the keyboard. Normally J.' },
      { key: 'LookRight', label: 'Right stick right', pad: 'RS Right', description: 'Pushes the right stick right from the keyboard. Normally L.' },
    ],
  },
]

/** Display settings, including the in-game overlay. */
export const graphicsTabFields: string[] = [
  'console',
  'display_mode',
  'gameDisplay',
  'hdr',
  'hdr_peak_brightness',
  'hdr_black_level',
  'hdr_brightness',
  'hdr_paper_white',
  'aspectRatio',
  'resolution',
  'ultrawide',
  'noLetterbox',
  'allowTearing',
  'vsync',
  'frame_rate',
  'frame_pacing',
  'gamma',
  'perf_overlay',
  'panel_scale',
  'panel_key',
  'menu_key',
  'first_person_key',
  'perf_alerts',
  'hidePipelineBanner',
  'background_fps',
  'background_mute',
]

/** HDR picture sliders, used only while HDR10 is on. The first and last are in nits. */
export const hdrSliderFields: string[] = ['hdr_peak_brightness', 'hdr_black_level', 'hdr_brightness', 'hdr_paper_white']

/** Controller settings. */
export const dualsenseFields: string[] = ['dsInput', 'dsTriggers', 'dsTriggerStrength', 'dsLightbar', 'dsHaptics']

/** What each button presses during gameplay. */
export const remapFields: string[] = [
  'controller_remap_cross', 'controller_remap_circle', 'controller_remap_square', 'controller_remap_triangle',
  'controller_remap_l1', 'controller_remap_r1', 'controller_remap_l2', 'controller_remap_r2',
  'controller_remap_l3', 'controller_remap_r3',
  'controller_remap_up', 'controller_remap_down', 'controller_remap_left', 'controller_remap_right',
  'controller_remap_options', 'controller_remap_touchpad_click',
]

/** Where the player is, for which buttons an action is done with: each seat
 * the game tells apart has its own, as in F10. Swimming is on foot. */
export type RemapSet = 'foot' | 'drive' | 'boat' | 'fly' | 'drone'
export const remapSets: RemapSet[] = ['foot', 'drive', 'boat', 'fly', 'drone']

/** The options of a set's buttons, in the order of remapFields. */
export function remapFieldsOf(set: RemapSet): string[] {
  return set === 'foot' ? remapFields : remapFields.map(key => key.replace('controller_remap_', `controller_remap_${set}_`))
}

/** Every set's options. */
export const allRemapFields: string[] = remapSets.flatMap(remapFieldsOf)

/** A row of the Controller tab: an action, the set it is done in (none: every
 * set alike) and its button by default, a place in remapFields. As F10 has them. */
export type PadAction = { label: string; about: string; set: RemapSet | null; button: number }

const pad = (label: string, set: RemapSet | null, button: number, about: string): PadAction => ({ label, set, button, about })

export const padActions: PadAction[] = [
  pad('Sprint / Confirm', 'foot', 0, 'Run, swim faster, and say yes in menus.'),
  pad('Jump / Climb', 'foot', 2, 'Jump, or climb what is in front of you.'),
  pad('Crouch', 'foot', 8, 'Duck down, or stand back up.'),
  pad('Look behind', 'foot', 9, 'See what is behind you.'),
  pad('Enter vehicle', 'foot', 3, 'Climb into a vehicle.'),
  pad('Interact', 'foot', 13, 'Use what is near you, or open the partner menu.'),
  pad('D-pad left', 'foot', 12, 'Does what the game shows for left on the D-pad.'),
  pad('Fire', 'foot', 7, 'Shoot, or attack up close.'),
  pad('Aim', 'foot', 6, 'Point your weapon.'),
  pad('Reload / Cancel', 'foot', 1, 'Reload, go back in menus, or hit someone.'),
  pad('Weapon wheel', 'foot', 4, 'Hold it to pick a weapon.'),
  pad('Take cover', 'foot', 5, 'Hide behind something.'),
  pad('Accelerate', 'drive', 7, 'Speed up a car or bike.'),
  pad('Brake', 'drive', 6, 'Slow down a car or bike.'),
  pad('Handbrake', 'drive', 0, 'Pull the handbrake.'),
  pad('Horn', 'drive', 8, 'Sound the horn.'),
  pad('Fire from vehicle', 'drive', 5, 'Shoot from a car or bike.'),
  pad('Weapon wheel', 'drive', 4, 'Hold it to pick a weapon while you drive.'),
  pad('Look behind', 'drive', 9, 'See what is behind your car or bike.'),
  pad('Radio', 'drive', 12, 'Use the radio.'),
  pad('Headlights', 'drive', 13, 'Switch the headlights.'),
  pad('Exit vehicle', 'drive', 3, 'Leave the car or bike.'),
  pad('Throttle / Accelerate', 'fly', 7, 'Add power in a plane, helicopter or blimp.'),
  pad('Yaw left', 'fly', 2, 'Swing the nose to the left.'),
  pad('Yaw right', 'fly', 1, 'Swing the nose to the right.'),
  pad('Fire', 'fly', 5, 'Shoot from the aircraft.'),
  pad('Landing gear', 'fly', 8, 'Put the wheels up or down.'),
  pad('Exit aircraft', 'fly', 3, 'Leave the aircraft.'),
  pad('Drone up', 'drone', 7, 'Make a drone go up. Drones use buttons of their own.'),
  pad('Drone down', 'drone', 6, 'Make a drone go down. Drones use buttons of their own.'),
  pad('Accelerate', 'boat', 7, 'Speed up a boat.'),
  pad('Brake', 'boat', 6, 'Slow down a boat.'),
  pad('Boat jump', 'boat', 2, 'Make the boat jump.'),
  pad('Horn', 'boat', 8, "Sound the boat's horn."),
  pad('Fire from boat', 'boat', 5, 'Shoot from a boat.'),
  pad('Look behind', 'boat', 9, 'See what is behind your boat.'),
  pad('Exit boat', 'boat', 3, 'Leave the boat.'),
  pad('Swim faster', 'foot', 0, 'Swim faster. Shares its button with Sprint / Confirm on foot.'),
  pad('Phone', null, 10, 'Take out your phone, or go up in menus. The same on foot and in vehicles.'),
  pad('Quick navigation', null, 11, 'Hold it to open quick navigation. The same on foot and in vehicles.'),
  pad('Map', null, 15, 'See the map. The same on foot and in vehicles.'),
  pad('Pause menu', null, 14, 'Pause the game. The same on foot and in vehicles.'),
]

/** The row key of padActions' `at`. */
export const padKey = (at: number): string => 'pad:' + at
/** The action of a row key, if it is one. */
export function padActionOf(key: string): PadAction | undefined {
  return key.startsWith('pad:') ? padActions[Number(key.slice(4))] : undefined
}

const padKeys = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, at) => padKey(from + at))

/** Said under the section of flying. */
export const flyingNote = 'With Aircraft bumper yaw on (under Controls), L1 and R1 turn the aircraft, Cross fires and Square opens the weapon wheel.'

/** Said under the section of boats and swimming. */
export const swimmingNote = 'Swimming shares its buttons with On foot, so a change here changes both.'

/** What the DualSense Edge's back buttons press: off, or a button. */
export const edgeFields: string[] = [
  'controller_edge_left_paddle', 'controller_edge_right_paddle', 'controller_edge_left_fn', 'controller_edge_right_fn',
]

export type SettingGroup = { label: string; keys: string[]; note?: string }

/** The Controller buttons page, as F10's Controller tab: the actions in its
 * groups and order, then the Edge's back buttons. */
export const controllerGroups: SettingGroup[] = [
  { label: 'On foot', keys: padKeys(0, 6) },
  { label: 'Combat', keys: padKeys(7, 11) },
  { label: 'Driving', keys: padKeys(12, 21) },
  { label: 'Flying', keys: padKeys(22, 29), note: flyingNote },
  { label: 'Boats and swimming', keys: padKeys(30, 37), note: swimmingNote },
  { label: 'Phone and menus', keys: padKeys(38, 41) },
  { label: 'DualSense Edge', keys: edgeFields },
]

/** Response of each controller stick (applied live). */
export const stickFields: string[] = [
  'left_stick_sensitivity',
  'left_stick_curve',
  'right_stick_sensitivity',
  'right_stick_curve',
]

/** Screen effects and camera settings. */
export const postfxFields: string[] = [
  'motion_blur',
  'depth_of_field',
  'color_filter',
  'vignette',
  'aim_vignette',
  'dark_edges',
  'heat_haze',
  'first_person',
  'first_person_fov',
]

/** World detail & population: lower to cut CPU load in the city (applied live). */
export const worldFields: string[] = ['texture_detail', 'texture_sharpness', 'anisotropic_filtering', 'full_reflections', 'draw_scale', 'crowd_density', 'traffic_density']

export const neuralRenderingFields = [
  'neural_rendering',
  'neural_rendering_scale',
  'neural_rendering_passes',
  'neural_rendering_style',
  'neural_rendering_strength',
  'neural_rendering_detail',
  'neural_rendering_local_tone',
  'neural_rendering_skin_detail',
  'neural_rendering_auto_mask',
  'neural_rendering_preset',
]

export const upscalingTabFields: string[] = [
  'upscaler',
  'upscaler_mode',
  'ray_reconstruction',
  'raw_reflections',
  'rrPreset',
  'dlssPreset',
  ...neuralRenderingFields,
  'upscaler_sharpening',
  'frame_generation',
  'frame_generator',
  'useMfgUnlocker',
  'reflex',
  'frame_warp',
  'frame_warp_reach',
]

/** Game & everyday paths tab (launch preference + core user directories). */
export const gameTabLaunchFields: string[] = ['gameLanguage', 'autoMinimize', 'skipIntro', 'steadierSound', 'weatherFix', 'rainFix']
export const gameTabPathKeys: (keyof Paths)[] = ['gameDir', 'larpExe', 'dataDir', 'cacheDir', 'bindings']

/** Advanced tuning fields moved cleanly out of everyday tabs. */
export const advancedEngineFields: string[] = [
  'rain_fix',
  'dlssInt8',
  'upscaler_sharpener',
  'asyncCompute',
  'prepareMode',
  'lazyPipelines',
  'missingFirst',
  'farPlants',
  'steadyLight',
  'firstSpeed',
  'waterOrder',
  'phoneExposure',
  'waterGlass',
  'gpuCrashDiagnostics',
  'gpuCrashAuto',
  'subrenderWorkers',
  'mipBias',
  'streamBudget',
  'cardBudget',
  'keptMipsMb',
  'dstorageCacheGb',
  'scaling_mode',
  'taa',
  'motion_blur_limit',
  'motion_blur_scale',
  'sync_interval',
]

export const advancedOverrideFields: string[] = ['mfgUnlocker', 'ultimateEdition', 'viceCityPack']

/** Friendly player-facing description overrides for common settings.ini fields. */
export const friendlyDescriptions: Record<string, string> = {
  perf_overlay: 'Shows your FPS in the game as soon as it starts.',
  perf_alerts: 'Auto warns you when memory or shaders slow the game, and F11 hides it. Always shows what limits your FPS. Off shows nothing.',
  first_person: 'See the game through your character’s eyes, on foot and in vehicles. F7 switches while you play.',
  first_person_fov: 'How much you can see around you. Higher shows more. Zoom still works.',
  rain_fix: 'You changed this in the F10 menu, and that choice is in use. Reset it to use Rain fix above.',
  display_mode: 'Fill the whole screen, or play in a window. Alt+Enter switches while you play.',
  hdr: 'Brighter highlights on HDR screens. Turn HDR on in the Windows display settings first.',
  hdr_peak_brightness: 'How bright your screen can get. Set it too high and bright areas turn plain white.',
  hdr_black_level: 'How dark the dark parts are. Raise it if you can’t see into shadows.',
  hdr_brightness: 'How bright the whole picture is in HDR.',
  hdr_paper_white: 'How bright the HUD, menus and subtitles are.',
  resolution: '',
  frame_rate: '',
  background_fps: 'Leaves more of your PC to other programs while you are in another window.',
  background_mute: 'Turns the game sound off while you are in another window.',
  sticky_keys_guard: 'Stops Windows asking about Sticky Keys when you press Shift five times in the game. If you use Sticky Keys, they keep working.',
  frame_pacing: 'Spaces frames evenly, so the game looks smoother below your FPS limit. Controls may react a little slower.',
  upscaler: '',
  upscaler_mode: 'The lower the mode, the more FPS you get and the softer the picture. DLAA draws at full size, so it looks best and runs slowest.',
  ray_reconstruction: 'Uses DLSS AI to clean up grainy reflections and shadows. Uses more video memory.',
  raw_reflections: 'Clearer reflections, above all on water, but fewer FPS. Needs DLSS and Ray Reconstruction, which stay on while this runs. If it fails while you play, restart the game to get your FPS back. Restart required.',
  neural_rendering: 'AI lighting for RTX cards. Very heavy on FPS and video memory.',
  neural_rendering_scale: 'Lower gives more FPS, with softer lighting detail.',
  neural_rendering_passes: 'How many times the AI goes over each picture. More costs FPS and video memory. Cards with 8 GB, or little memory free, always use 1x.',
  neural_rendering_style: "Natural keeps the game's own colors. Standard and Cinematic add more contrast and darker shadows.",
  neural_rendering_strength: "How much of the AI picture is mixed in. Lower keeps more of the game's own lighting.",
  neural_rendering_detail: 'How much fine surface detail the AI adds. Lower looks softer.',
  neural_rendering_local_tone: 'How much extra contrast the AI adds in small areas. It starts at 0%.',
  neural_rendering_skin_detail: 'How much detail the AI adds to skin. Auto lets the AI model decide.',
  neural_rendering_auto_mask: 'Lets the AI find people and nearby things in the picture by itself. It starts on.',
  neural_rendering_preset: 'Which AI model to use. A is the main one, B is lighter and faster, and Auto lets the driver choose.',
  upscaler_sharpening: '',
  upscaler_sharpener: 'How edges are sharpened. RCAS looks most natural, CAS brings out small details, and NIS is strongest on edges.',
  frame_generation: 'Adds in-between frames so movement looks smoother. Controls react a little slower, so use it only if you already get 40 FPS or more.',
  frame_generator: 'What makes the extra frames. DLSS needs an RTX card. FSR and XeSS work on most cards.',
  reflex: 'Makes the game react faster to your mouse and controller. Boost also keeps the graphics card running fast, which uses more power.',
  frame_warp: 'Experimental, RTX only. Moves the picture with your aim so it feels quicker. Needs an upscaler.',
  frame_warp_reach: 'How far Frame Warp may move the picture at once. Above 1.9° the screen edges can blur.',
  texture_detail: 'How detailed surfaces look up close. Turn this down first if you run out of video memory. Each step halves the texture size.',
  texture_sharpness: 'Sharp keeps surfaces crisp while upscaling. Pick Soft if metal grilles or clothes seem to sparkle. Off looks blurrier.',
  anisotropic_filtering: 'Keeps roads, floors and walls clear when you look along them. Off uses the game’s own lower setting. After you change it, some shaders are prepared again at the next start.',
  full_reflections: 'Makes reflections in water and glass clearer. Costs some FPS.',
  decoration_resolution_shift: 'How sharp tattoos and decals are (0 = full, 3 = 1/8). Restart required.',
  motion_blur: '',
  depth_of_field: 'Blurs things the camera isn’t focused on, mostly in cutscenes.',
  color_filter: "Takes out some of the game's yellow tint. 0% changes nothing, 100% takes out the most.",
  vignette: 'Makes the corners of the screen darker.',
  aim_vignette: 'Makes the corners darker while you aim or drive fast.',
  dark_edges: 'Makes the edges of the picture darker. If they look blocky with this off, turn it back on.',
  heat_haze: 'Wavy air above hot roads and engines.',
  draw_scale: 'How far away things stay detailed. Turn it down for more FPS, most of all in the city.',
  crowd_density: 'How many people are on the streets. Fewer helps FPS in busy places.',
  traffic_density: 'How many cars are around, moving or parked. Fewer helps FPS in busy places.',
  menu_key: 'The key that opens the settings menu in the game. Reset puts it back to F10.',
  first_person_key: 'The key that switches to first person. Choose Off to use F7 for something else.',
  panel_key: 'The key that switches the performance overlay between Off, Simple and Full. Choose Off for no key.',
  panel_scale: 'How big the performance overlay is. Large sizes shrink to fit your screen.',
  left_stick_sensitivity: 'How strongly the left stick reacts. Below 100%, you move slower even with the stick pushed all the way.',
  left_stick_curve: 'Quadratic makes small stick movements gentler, so it is easier to be precise.',
  right_stick_sensitivity: 'How strongly the right stick reacts. Below 100%, the camera turns slower even with the stick pushed all the way.',
  right_stick_curve: 'Quadratic makes small stick movements gentler, so it is easier to be precise.',
  gamma: '',
  scaling_mode: 'How large the game is drawn when upscaling is TAAU.',
  taa: 'Smooths jagged edges by mixing several frames together.',
  motion_blur_limit: '',
  motion_blur_scale: '',
  sync_interval: 'With VSync on, 2 shows a new picture on every second screen refresh. It only sets your FPS when the frame rate limit is off.',
}

export const decorationResolution = {
  label: 'Decoration texture resolution',
  choices: {
    '0': '0 (Full resolution)',
    '1': '1 (Half)',
    '2': '2 (Quarter)',
    '3': '3 (One eighth)',
  } as Record<string, string>,
}

export interface SegmentedOption {
  value: string
  label: string
  matches?: string[]
  disabled?: boolean
  title?: string
}

// These settings present "default" and "off" as one position.
// Keep their distinct write values. Other off/on definitions also expose Auto.
export const titleSwitchOff: Partial<Record<string, string>> = {
  hdr: 'default',
  first_person: 'off',
  ray_reconstruction: 'off',
  raw_reflections: 'off',
  full_reflections: 'off',
  neural_rendering: 'off',
  frame_warp: 'off',
}

export const automaticSwitchOptions: SegmentedOption[] = [
  { value: 'default', label: 'Auto' },
  { value: 'off', label: 'Off' },
  { value: 'on', label: 'On' },
]

const stickCurveOptions: SegmentedOption[] = [
  { value: 'default', label: 'Linear', matches: ['default', 'linear'] },
  { value: 'quadratic', label: 'Quadratic' },
]

export const segmentedTitleControls: Record<string, SegmentedOption[]> = {
  left_stick_curve: stickCurveOptions,
  right_stick_curve: stickCurveOptions,
  display_mode: [
    { value: 'default', label: 'Borderless', matches: ['default', 'borderless'] },
    { value: 'windowed', label: 'Windowed' },
  ],
  frame_rate: [
    { value: 'default', label: 'Auto' },
    { value: '20', label: '20' },
    { value: '30', label: '30' },
    { value: '40', label: '40' },
    { value: '60', label: '60' },
    { value: '120', label: '120' },
  ],
  background_fps: [
    { value: 'off', label: 'Off', matches: ['default', 'off'] },
    { value: '15', label: '15' },
    { value: '30', label: '30' },
    { value: '60', label: '60' },
  ],
  perf_overlay: [
    { value: 'off', label: 'Off', matches: ['default', 'off'] },
    { value: 'simple', label: 'Simple' },
    { value: 'full', label: 'Full' },
  ],
  perf_alerts: [
    { value: 'auto', label: 'Auto', matches: ['default', 'auto'] },
    { value: 'always', label: 'Always' },
    { value: 'off', label: 'Off' },
  ],
  upscaler: [
    { value: 'default', label: 'Auto' },
    { value: 'off', label: 'Game Default (TAAU)' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  neural_rendering_scale: [
    { value: 'default', label: '100%', matches: ['default', '100%'] },
    { value: '75%', label: '75%' },
    { value: '50%', label: '50%' },
    { value: '25%', label: '25%' },
  ],
  neural_rendering_passes: [
    { value: 'default', label: '1×', matches: ['default', '1x'] },
    { value: '2x', label: '2×' },
    { value: '3x', label: '3×' },
  ],
  neural_rendering_style: [
    { value: 'default', label: 'Natural', matches: ['default', 'natural'] },
    { value: 'standard', label: 'Standard' },
    { value: 'cinematic', label: 'Cinematic' },
  ],
  neural_rendering_strength: [
    { value: 'default', label: '100%', matches: ['default', '100%'] },
    { value: '80%', label: '80%' },
    { value: '60%', label: '60%' },
    { value: '40%', label: '40%' },
    { value: '20%', label: '20%' },
  ],
  neural_rendering_detail: [
    { value: 'default', label: '100%', matches: ['default', '100%'] },
    { value: '75%', label: '75%' },
    { value: '50%', label: '50%' },
    { value: '25%', label: '25%' },
    { value: '0%', label: '0%' },
  ],
  neural_rendering_local_tone: [
    { value: 'default', label: '0%', matches: ['default', '0%'] },
    { value: '25%', label: '25%' },
    { value: '50%', label: '50%' },
    { value: '75%', label: '75%' },
    { value: '100%', label: '100%' },
  ],
  neural_rendering_skin_detail: [
    { value: 'default', label: 'Auto', matches: ['default', 'auto'] },
    { value: '0%', label: '0%' },
    { value: '25%', label: '25%' },
    { value: '50%', label: '50%' },
    { value: '75%', label: '75%' },
    { value: '100%', label: '100%' },
  ],
  neural_rendering_auto_mask: [
    { value: 'default', label: 'On', matches: ['default', 'on'] },
    { value: 'off', label: 'Off' },
  ],
  neural_rendering_preset: [
    { value: 'default', label: 'Auto', matches: ['default', 'auto'] },
    { value: 'A', label: 'A' },
    { value: 'B', label: 'B' },
  ],
  upscaler_sharpener: [
    { value: 'default', label: 'RCAS', matches: ['default', 'rcas'] },
    { value: 'cas', label: 'CAS' },
    { value: 'nis', label: 'NIS' },
  ],
  frame_generation: [
    { value: 'default', label: 'Off', matches: ['default', 'off'] },
    { value: '2x', label: '2×' },
    { value: '3x', label: '3×' },
    { value: '4x', label: '4×' },
  ],
  frame_generator: [
    { value: 'default', label: 'Auto' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  reflex: [
    { value: 'default', label: 'Auto' },
    { value: 'off', label: 'Off' },
    { value: 'on', label: 'On' },
    { value: 'boost', label: 'Boost' },
  ],
  texture_detail: [
    { value: 'default', label: 'Full', matches: ['default', 'full'] },
    { value: '1 level down', label: 'Half' },
    { value: '2 levels down', label: 'Quarter' },
  ],
  texture_sharpness: [
    { value: 'default', label: 'Sharp', matches: ['default', 'sharp'] },
    { value: 'soft', label: 'Soft' },
    { value: 'off', label: 'Off' },
  ],
  anisotropic_filtering: [
    { value: 'default', label: 'On', matches: ['default', 'on'] },
    { value: 'off', label: 'Off' },
  ],
  taa: [
    { value: 'default', label: 'Auto' },
    { value: '0', label: 'Off' },
    { value: '1', label: 'On' },
    { value: '2', label: 'On (alternate)' },
  ],
  motion_blur: automaticSwitchOptions,
}

export function isBinarySwitchDef(def: Definition): boolean {
  return def.choices.length === 2 && def.choices[0] === 'off' && def.choices[1] === 'on'
}

export function advancedGroup({ key }: Definition): string {
  if (key.includes('shadow') || key.startsWith('rt_') || key === 'bvh_quality') return 'Shadows and ray tracing'
  if (
    /(lighting|illumination|transmission|subsurface|volumetrics|lens_flares|timecycle)/.test(key) &&
    !key.startsWith('water_')
  ) {
    return 'Lighting and fog'
  }
  if (/(water|mirror|reflection|ssro)/.test(key)) return 'Water and reflections'
  if (key.startsWith('vehicle_') || key.startsWith('ped_')) return 'World, vehicles and people'
  if (/(lod|texture|tex_|mip|cull|imposter)/.test(key) && !key.startsWith('weapon_')) return 'Textures and distance'
  return 'World, vehicles and people'
}

export const advancedGroups = [
  'Shadows and ray tracing',
  'Lighting and fog',
  'Water and reflections',
  'Textures and distance',
  'World, vehicles and people',
]

export const runtimeHighlights: Record<string, string> = {
  agility: 'Core D3D12',
  sdl: 'Window & Input',
  dlss: 'RTX Upscaling',
  'dlss-rr': 'RTX Ray Reconstruction',
  'dlss-latewarp': 'RTX Reflex 2 Frame Warp',
  'dlss-int8': 'RTX 20/30 INT8 Acceleration',
  fsr: 'Universal FSR',
  xess: 'Intel XeSS SR + FG',
  streamline: 'DLSS Frame Gen + Reflex',
  mfg: 'RTX 20/30/40 DLSS FG Unlocker',
}

/* Crisp 1.5px stroke monochrome SVG icons (100% inline, CSP 'self' compliant) */
export const icons = {
  mods: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 5.5h2.2a1.4 1.4 0 1 1 2.6 0H10v2.3a1.4 1.4 0 1 1 0 2.6V13H3V5.5Z"/></svg>`,
  setup: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 1.8 13.2 4v3.6c0 3.1-2.2 5.6-5.2 6.6-3-1-5.2-3.5-5.2-6.6V4L8 1.8Z"/><path d="m5.6 8 1.7 1.7 3.2-3.4"/></svg>`,
  play: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M4.2 2.8a.6.6 0 0 1 .9-.52l8.1 4.8a.6.6 0 0 1 0 1.04l-8.1 4.8a.6.6 0 0 1-.9-.52V2.8Z"/></svg>`,
  stop: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1.2"/></svg>`,
  shaders: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2 13.5 5.4v5.2L8 13.8 2.5 10.6V5.4L8 2.2Z"/><path d="M2.5 5.4 8 8.6l5.5-3.2M8 8.6v5.2"/></svg>`,
  settings: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M2.5 4.2h11M2.5 8h11M2.5 11.8h11"/><circle cx="5.5" cy="4.2" r="1.5" fill="var(--bg-elevated)"/><circle cx="10.5" cy="8" r="1.5" fill="var(--bg-elevated)"/><circle cx="6.8" cy="11.8" r="1.5" fill="var(--bg-elevated)"/></svg>`,
  runtimes: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13.5 5 8 8 2.5 5 8 2Z"/><path d="M2.5 8 8 11l5.5-3"/><path d="M2.5 11 8 14l5.5-3"/></svg>`,
  benchmark: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 11.5a5.5 5.5 0 1 1 11 0"/><path d="M8 11.5l2.6-3.4"/><path d="M2.5 13.5h11"/></svg>`,
  console: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="2.5" width="12" height="11" rx="1.8"/><path d="M4.8 6.4 7 8.4l-2.2 2M8.4 10.4h2.8"/></svg>`,
  palette: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 2.2a5.8 5.8 0 0 1 0 11.6V2.2Z" fill="currentColor"/></svg>`,
  search: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="7.2" cy="7.2" r="4.5"/><path d="m10.8 10.8 2.8 2.8"/></svg>`,
  revert: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 5.5H10a3.5 3.5 0 1 1 0 7H6.5"/><path d="M6.2 3.2 3.8 5.5l2.4 2.3"/></svg>`,
  folder: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 4.2A1.2 1.2 0 0 1 3.2 3h3l1.3 1.5h5.3A1.2 1.2 0 0 1 14 5.7v6.1a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 11.8V4.2Z"/></svg>`,
  code: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5.5 4 1.8 8l3.7 4M10.5 4l3.7 4-3.7 4"/></svg>`,
  copy: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5.5" y="5.5" width="8" height="8" rx="1.2"/><path d="M10.5 5.5V3.7A1.2 1.2 0 0 0 9.3 2.5H3.7a1.2 1.2 0 0 0-1.2 1.2v5.6a1.2 1.2 0 0 0 1.2 1.2h1.8"/></svg>`,
  check: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m3.5 8.4 3 3 6-6.4"/></svg>`,
  shieldCheck: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13 4v4c0 3.1-2.1 5.1-5 6-2.9-.9-5-2.9-5-6V4l5-2Z"/><path d="m5.8 8.1 1.5 1.5 3.1-3.3"/></svg>`,
  warn: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M8 3v5.6"/><circle cx="8" cy="12.4" r=".5" fill="currentColor"/></svg>`,
  clock: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="8" r="5.7"/><path d="M8 5v3.2l2 1.3"/></svg>`,
  chevron: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m4.5 6.2 3.5 3.6 3.5-3.6"/></svg>`,
  close: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true"><path d="m4.2 4.2 7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  edit: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m3 10.5-.5 3 3-.5 7.5-7.5-2.5-2.5L3 10.5Zm6-6 2.5 2.5"/></svg>`,
  trash: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 4.5h11M6 4.5V2.8h4v1.7m2 0-.6 8.5H4.6L4 4.5m2.5 2.5v3.5m3-3.5v3.5"/></svg>`,
  spark: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2v11.6M2.2 8h11.6M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  refresh: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 8a5 5 0 1 1-1.3-3.4L13 6"/><path d="M13 2.8V6H9.8"/></svg>`,
  download: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.5v7.8M5 7.5 8 10.6l3-3.1M3 13h10"/></svg>`,
  upload: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 10.5V2.7M5 5.6 8 2.5l3 3.1M3 13h10"/></svg>`,
  info: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 7.3v3.5"/><circle cx="8" cy="5.1" r=".6" fill="currentColor" stroke="none"/></svg>`,
  arrowRight: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 8h9M8.8 4.2 12.5 8l-3.7 3.8"/></svg>`,
  chat: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1.8 3.6A1.4 1.4 0 0 1 3.2 2.2h6.2a1.4 1.4 0 0 1 1.4 1.4v3.8a1.4 1.4 0 0 1-1.4 1.4H5.6L3.2 10.6V8.8A1.4 1.4 0 0 1 1.8 7.4V3.6Z"/><path d="M12.6 5.6h.2a1.4 1.4 0 0 1 1.4 1.4v3.6a1.4 1.4 0 0 1-1.4 1.4v1.8l-2.4-1.8H7.8a1.4 1.4 0 0 1-1.3-.9"/></svg>`,
  winMin: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M3.5 8.5h9"/></svg>`,
  winMax: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1"/></svg>`,
  winRestore: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.2" y="5" width="7.8" height="7.8" rx="1"/><path d="M5.5 5V3.8a1 1 0 0 1 1-1h5.8a1 1 0 0 1 1 1v5.8a1 1 0 0 1-1 1H11"/></svg>`,
  winClose: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" aria-hidden="true"><path d="m4 4 8 8M12 4l-8 8"/></svg>`,
}

// Mirror the title presets. Runtime eligibility also requires working DLSS and
// verified memory budgets for the output that the game actually creates.
const seriesSNative = new Set(['1280x720', '1280x800', '1664x936', '1680x1050', '1920x1080', '1920x1200', '2560x1440'])

type Display = Pick<Hardware, 'displayWidth' | 'displayHeight'>

const fallbackResolutions = [
  '5120x2160', '5120x1440', '3840x2400', '3840x2160', '3840x1600', '3840x1080',
  '3440x1440', '2880x1920', '2880x1800', '2560x1600', '2560x1440', '2560x1080',
  '2160x1440', '1920x1200', '1920x1080', '1680x1050', '1664x936', '1600x1200',
  '1600x900', '1440x1080', '1440x900', '1280x960', '1280x800', '1280x720',
]

export function resolutionChoices(definitions: ReadonlyMap<string, Definition>): readonly string[] {
  return definitions.get('resolution')?.choices ?? fallbackResolutions
}

export const aspectRatios = ['16:9', '16:10', '21:9', '32:9', '3:2', '4:3'] as const
type Aspect = typeof aspectRatios[number]

// Match settings::aspect_group, including rounded and ultrawide display modes.
export function aspectGroup(width?: number | null, height?: number | null): Aspect | undefined {
  if (!width || !height) return
  return aspectRatios.find(ratio => {
    const [x, y] = ratio.split(':').map(Number)
    const a = width * y, b = height * x
    return Math.max(a, b) * 100 <= Math.min(a, b) * 103
  })
}

export function resolutionAspect(size: string): Aspect | undefined {
  const [w, h] = size.split('x').map(Number)
  return aspectGroup(w, h)
}

export function displayAspect(display?: Display): Aspect | undefined {
  return aspectGroup(display?.displayWidth, display?.displayHeight)
}

export function resolutionGroups(sizes: readonly string[], display?: Display) {
  const first = displayAspect(display)
  const order = first ? [first, ...aspectRatios.filter(a => a !== first)] : aspectRatios
  return order.map(aspect => ({ aspect, sizes: sizes.filter(size => resolutionAspect(size) === aspect) }))
    .filter(group => group.sizes.length)
}

// Only the output size is saved. Keep an explicit choice until its group changes.
export function resolutionForAspect(aspect: string, launch: LaunchOptions, sizes: readonly string[], display?: Display): string {
  if (aspect === 'default') return 'default'
  if (resolutionAspect(launch.resolution) === aspect) return launch.resolution
  const output = outputSize(launch.console, launch.resolution, display, launch.ultrawide)
  const height = Number(output.split('x')[1])
  const group = sizes.filter(size => resolutionAspect(size) === aspect)
  return group.find(size => {
    const [w, h] = size.split('x').map(Number)
    return h <= height && w <= (display?.displayWidth || Infinity) && h <= (display?.displayHeight || Infinity)
  }) ?? group.at(-1) ?? launch.resolution
}

// Keep new presets manual-only, matching AUTO_SIZES in hardware.rs.
const autoSizes = [
  '3840x2400', '3840x2160', '3440x1440', '2560x1600', '2560x1440', '1920x1200',
  '1920x1080', '1680x1050', '1664x936', '1280x800', '1280x720',
]

// Same result as hardware::auto_output: Ultrawide fills the display at its own
// size, otherwise choices are ranked in descending pixel count.
export function outputSize(profile: string, resolution: string, display?: Display, ultrawide = false): string {
  if (resolution !== 'default') return resolution
  const { displayWidth: width, displayHeight: height } = display ?? {}
  const x = profile === 'series-x'
  if (width == null || height == null) return x ? '3840x2160' : '1920x1080'
  if (ultrawide && width >= 640 && width <= 7680 && height >= 360 && height <= 4320) return `${width}x${height}`
  const cap = x ? 3840 * 2400 : 2560 * 1440
  let largest: string | undefined
  for (const size of autoSizes) {
    const [w, h] = size.split('x').map(Number)
    if (w > width || h > height || w * h > cap) continue
    if (w * height === h * width) return size
    largest ??= size
  }
  return largest ?? '1280x720'
}

export function fitBadges(key: string, launch: LaunchOptions, display?: Display): string[] {
  switch (key) {
    case 'ray_reconstruction':
    case 'neural_rendering': return ['Experimental', 'Heavy VRAM']
    case 'frame_warp': return ['Experimental']
    case 'dlssPreset': return ['M', 'L'].includes(launch.dlssPreset) ? ['Experimental'] : []
    case 'frame_generation': return ['Heavy VRAM']
    case 'console': return launch.console === 'series-x' ? ['Heavy VRAM'] : []
    case 'resolution': {
      const [w, h] = outputSize(launch.console, launch.resolution, display, launch.ultrawide).split('x').map(Number)
      return h >= 1440 || w * h >= 2560 * 1440 ? ['Heavy VRAM'] : []
    }
    default: return []
  }
}

export function allowsNative(profile: string, resolution: string, upscaler: string, nvidia: boolean, display?: Display, ultrawide = false): boolean {
  if (profile !== 'series-s') return true
  return nvidia && (upscaler === 'dlss' || upscaler === 'default')
    && seriesSNative.has(outputSize(profile, resolution, display, ultrawide))
}

const renderScales = new Map([
  ['native', 1], ['ultra quality', 0.77], ['quality', 2 / 3],
  ['balanced', 0.58], ['performance', 0.5], ['ultra performance', 1 / 3],
])

export function defaultUpscalerMode(profile: string): string {
  return profile === 'series-s' ? 'quality' : 'performance'
}

// Preview the requested size. F9 reports the actual dispatch after any backend fallback.
export function renderDimensions(profile: string, resolution: string, mode: string, upscaler: string, nvidia: boolean, display?: Display, ultrawide = false): string {
  const output = outputSize(profile, resolution, display, ultrawide)
  const backend = upscaler === 'default' ? (nvidia ? 'dlss' : 'fsr') : upscaler
  const effective = mode === 'default' || mode === 'auto' ? defaultUpscalerMode(profile)
    : mode === 'native' && !allowsNative(profile, output, upscaler, nvidia) ? 'quality' : mode
  const scale = renderScales.get(effective)
  if (!scale || !/^\d+x\d+$/.test(output) || !['dlss', 'fsr', 'xess'].includes(backend)) return ''
  const unit = backend === 'dlss' && scale === 1 ? 1 : 16
  return output.split('x').map(Number).map(side =>
    Math.max(1, Math.min(Math.floor(side / unit), Math.round(side * Math.fround(scale) / unit))) * unit
  ).join('×')
}

// Use the backend's discrete choices. Population steps are intentionally uneven.
export const percentageKeys = new Set([
  'draw_scale', 'crowd_density', 'traffic_density', 'panel_scale', 'left_stick_sensitivity', 'right_stick_sensitivity', 'color_filter',
])

export function percentageSlider(choices: string[], value: string, fallback = '100%') {
  const isDefault = value === 'default'
  const index = Math.max(0, choices.indexOf(isDefault ? fallback : value))
  const max = Math.max(0, choices.length - 1)
  return { index, min: 0, max, isDefault, text: choices[index] ?? fallback, pct: max ? 100 * index / max : 0 }
}

// Position zero restores the game camera (or the game's own HDR value). Every
// other position selects one choice from the runtime's settings table,
// including the lowest.
export function fovSlider(
  choices: string[],
  value: string,
  defaultLabel: string,
  format = (choice: string) => `${choice}°`,
) {
  const index = choices.indexOf(value) + 1
  const max = choices.length
  return {
    index, min: 0, max, isDefault: index === 0,
    text: index ? format(choices[index - 1]) : defaultLabel,
    pct: max ? 100 * index / max : 0,
  }
}

export function fovSetting(choices: string[], position: number): string {
  return choices[position - 1] ?? 'default'
}
