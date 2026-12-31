// English copy and relative costs are presentation metadata. Values, ranges,
// hardware gates and defaults always come from the native definitions.
export interface SettingCopy {
  label: string
  description?: string
  impact?: Partial<Record<'GPU' | 'VRAM' | 'CPU' | 'Latency', number>>
  tag?: string
}

export const settingCopy: Record<string, SettingCopy> = {
  preset: {
    label: 'Quality preset',
    description:
      'Sets upscaling, frame generation, textures, draw distance, people and traffic in one go, and resets LOD. Change one yourself (except frame generation) and this shows Custom.',
  },
  console: {
    label: 'Console quality',
    description: 'Which console the graphics are copied from. Series X looks better than Series S but needs more video memory.',
    impact: { GPU: 2, VRAM: 3 },
  },
  upscaler: {
    label: 'Upscaling',
    description:
      'Draws the game smaller, then enlarges it to fit your screen, which gives you more FPS. Auto picks the best one for your graphics card. TAAU is the one built into the game.',
    impact: { GPU: 2 },
  },
  upscaler_mode: {
    label: 'Upscaling mode',
    description:
      'The lower the mode, the more FPS you get and the softer the picture. DLAA draws at full size, so it looks best and runs slowest.',
    impact: { GPU: 3, VRAM: 1 },
  },
  upscaler_sharpening: {
    label: 'Sharpness',
    description: 'Makes edges stand out more. Turn it down if you see bright outlines around things.',
  },
  ray_reconstruction: {
    label: 'Ray Reconstruction',
    description:
      'Uses DLSS AI to clean up grainy reflections and shadows. Uses more video memory.',
    impact: { GPU: 2, VRAM: 2 },
    tag: 'Beta',
  },
  raw_reflections: {
    label: 'Raw reflections',
    description:
      'Clearer reflections, above all on water, but fewer FPS. Needs DLSS and Ray Reconstruction, which stay on while this runs. If it fails while you play, restart the game to get your FPS back. Restart required.',
    impact: { GPU: 2, VRAM: 1 },
    tag: 'Beta',
  },
  frame_generation: {
    label: 'Frame generation',
    description:
      'Adds in-between frames so movement looks smoother. Controls react a little slower, so use it only if you already get 40 FPS or more.',
    impact: { GPU: 1, VRAM: 2, Latency: 2 },
  },
  frame_generator: {
    label: 'Frame generation type',
    description:
      'What makes the extra frames. DLSS needs an RTX card. FSR and XeSS work on most cards.',
  },
  useMfgUnlocker: {
    label: 'Unlock frame generation',
    description:
      'Lets RTX 20/30 cards use DLSS Frame Generation while DLSS INT8 is off, and RTX 40 cards use 3×/4×. You don’t need it for 2× on RTX 40, or for any RTX 50 card.',
  },
  reflex: {
    label: 'NVIDIA Reflex',
    description:
      'Makes the game react faster to your mouse and controller. Boost also keeps the graphics card running fast, which uses more power.',
    impact: { Latency: 3 },
  },
  frame_warp: {
    label: 'Reflex Frame Warp',
    description:
      'Moves each picture to match your latest mouse movement just before you see it, so aiming feels quicker. The screen edges may look stretched.',
    impact: { Latency: 3 },
    tag: 'Beta',
  },
  texture_detail: {
    label: 'Texture quality',
    description: 'How detailed surfaces look up close. Turn this down first if you run out of video memory. Each step halves the texture size.',
    impact: { VRAM: 3 },
  },
  texture_sharpness: {
    label: 'Texture sharpness',
    description: 'Sharp keeps surfaces crisp while upscaling. Pick Soft if metal grilles or clothes seem to sparkle. Off looks blurrier.',
  },
  anisotropic_filtering: {
    label: '16x anisotropic filtering',
    description: 'Keeps roads, floors and walls clear when you look along them. Off uses the game’s own lower setting. After you change it, some shaders are prepared again at the next start.',
  },
  full_reflections: {
    label: 'Full-detail reflections',
    description: 'Makes reflections in water and glass clearer. Costs some FPS.',
    impact: { GPU: 2 },
  },
  draw_scale: {
    label: 'Draw distance',
    description:
      'How far away things stay detailed. Turn it down for more FPS, most of all in the city.',
    impact: { CPU: 3, GPU: 2 },
  },
  crowd_density: {
    label: 'Pedestrian density',
    description: 'How many people are on the streets. Fewer helps FPS in busy places.',
    impact: { CPU: 2 },
  },
  traffic_density: {
    label: 'Traffic density',
    description: 'How many cars are around, moving or parked. Fewer helps FPS in busy places.',
    impact: { CPU: 2 },
  },
  motion_blur: { label: 'Motion blur', impact: { GPU: 1 } },
  depth_of_field: {
    label: 'Depth of field',
    description: 'Blurs things the camera isn’t focused on, mostly in cutscenes.',
    impact: { GPU: 1 },
  },
  vignette: { label: 'Vignette', description: 'Makes the corners of the screen darker.' },
  aim_vignette: {
    label: 'Aim and speed vignette',
    description: 'Makes the corners darker while you aim or drive fast.',
  },
  dark_edges: {
    label: 'Dark screen edges',
    description: 'Makes the edges of the picture darker. If they look blocky with this off, turn it back on.',
  },
  heat_haze: { label: 'Heat haze', description: 'Wavy air above hot roads and engines.', impact: { GPU: 1 } },
  neural_rendering: {
    label: 'Neural Rendering',
    description: 'AI lighting for RTX cards. Very heavy on FPS and video memory.',
    impact: { GPU: 3, VRAM: 3 },
    tag: 'DLSS 5',
  },
  neural_rendering_scale: {
    label: 'Neural Rendering resolution',
    description: 'Lower gives more FPS, with softer lighting detail.',
  },
  neural_rendering_passes: { label: 'Neural Rendering passes', impact: { GPU: 3, VRAM: 3 } },
  neural_rendering_style: { label: 'Neural Rendering style' },
  neural_rendering_strength: { label: 'Neural Rendering strength' },
  neural_rendering_detail: { label: 'Neural Rendering detail' },
  neural_rendering_local_tone: { label: 'Neural Rendering local tone' },
  neural_rendering_skin_detail: { label: 'Neural Rendering skin detail' },
  neural_rendering_auto_mask: { label: 'Neural Rendering auto mask' },
  neural_rendering_preset: { label: 'Neural Rendering preset' },
  display_mode: { label: 'Display mode', description: 'Fill the whole screen, or play in a window. Alt+Enter switches while you play.' },
  gameDisplay: {
    label: 'Game display',
    description: 'Which screen the game opens on. If that screen is unplugged, your main one is used.',
  },
  aspectRatio: { label: 'Aspect ratio', description: 'The shape of your screen. Cider picks a resolution that fits it.' },
  resolution: { label: 'Resolution', impact: { GPU: 3, VRAM: 2 } },
  ultrawide: {
    label: 'Ultrawide options (uw-options.ini)',
    description: 'For very wide screens. Uses your screen’s own size and what you set in uw-options.ini. Works when Resolution is Auto.',
  },
  noLetterbox: {
    label: 'Remove letterboxing',
    description: 'Removes the black bars in cutscenes and when the camera drifts while you stand still.',
  },
  vsync: {
    label: 'VSync',
    description: 'Stops the picture from tearing in two when you move. Controls react a little slower.',
    impact: { Latency: 2 },
  },
  frame_rate: {
    label: 'Frame rate limit',
    description: 'The most FPS the game aims for. A steady lower number feels smoother than a high one that jumps around. 120 works your processor harder.',
    impact: { CPU: 2 },
  },
  frame_pacing: {
    label: 'Smooth frame pacing',
    description: 'Spaces frames evenly, so the game looks smoother below your FPS limit. Controls may react a little slower.',
    impact: { Latency: 1 },
  },
  background_fps: {
    label: 'Background frame rate limit',
    description: 'Leaves more of your PC to other programs while you are in another window.',
  },
  background_mute: {
    label: 'Mute in the background',
    description: 'Turns the game sound off while you are in another window.',
  },
  sticky_keys_guard: {
    label: 'Block Sticky Keys pop-up',
    description: 'Stops Windows asking about Sticky Keys when you press Shift five times in the game. If you use Sticky Keys, they keep working.',
  },
  gamma: { label: 'Gamma', description: 'Makes the picture lighter or darker when HDR is off. Higher is darker.' },
  hdr: { label: 'HDR', description: 'Brighter highlights on HDR screens. Turn HDR on in the Windows display settings first.' },
  hdr_peak_brightness: {
    label: 'Peak brightness',
    description: 'How bright your screen can get. Set it too high and bright areas turn plain white.',
  },
  hdr_paper_white: { label: 'HUD brightness', description: 'How bright the HUD, menus and subtitles are.' },
  hdr_black_level: {
    label: 'Black level',
    description: 'How dark the dark parts are. Raise it if you can’t see into shadows.',
  },
  hdr_brightness: { label: 'Picture brightness', description: 'How bright the whole picture is in HDR.' },
  perf_overlay: { label: 'Performance overlay' },
  panel_scale: { label: 'Performance overlay size' },
  menu_key: { label: 'Settings menu key' },
  first_person_key: { label: 'First-person key' },
  panel_key: { label: 'Performance overlay key' },
  perf_alerts: { label: 'Performance alerts' },
  hidePipelineBanner: {
    label: 'Shader progress bar',
    description: 'Shows how far the game has got while it prepares shaders in the background.',
  },
  enabled: {
    label: 'Keyboard and mouse',
    description: 'Turn this off if you only play with a controller. After a restart the game ignores your keyboard and mouse, and the cursor is free for other windows.',
  },
  nativeAim: {
    label: 'Raw mouse aim',
    description: 'Your aim follows the mouse exactly, with no controller-style speed-up.',
  },
  aimSensitivity: { label: 'Aim sensitivity', description: 'How fast your aim moves with the mouse.' },
  sensitivity: {
    label: 'Weapon wheel sensitivity',
    description: 'How fast the mouse turns the camera in menus and the weapon wheel, and everywhere when raw mouse aim is off.',
  },
  invertY: { label: 'Invert Y axis', description: 'Move the mouse up to look down, and down to look up.' },
  menuMouse: { label: 'Mouse cursor in menus', description: 'Use the mouse to click in menus and drag the map.' },
  wheelWeaponSwitch: { label: 'Scroll wheel switches weapons' },
  keybinds: { label: 'Key bindings', description: 'Choose which key or mouse button does what.' },
  buttons: { label: 'Controller buttons', description: 'Choose what each controller button does.' },
  prompts: { label: 'Button icons', description: 'Which buttons the game shows you: keyboard, Xbox or PlayStation.' },
  nativeActions: { label: 'Extra PC keys' },
  autoPadLayout: {
    label: 'Match controller layout',
    description: 'Keeps your keys matched to the controller layout you pick in the game.',
  },
  keyboardDriving: {
    label: 'Keyboard vehicle controls',
    description: 'Gives driving and flying their own PC-style keys. F5 turns it on or off in the game.',
  },
  vehicleAutoCenter: {
    label: 'Vehicle camera auto-center',
    description:
      'Swings the camera back behind you after you stop moving the mouse in a vehicle. Console uses the game’s own timing. F8 changes it in the game.',
  },
  sprintMode: {
    label: 'Sprint input',
    description:
      'How the Sprint key presses the button for you. Pick the one that matches your controller layout in the game.',
  },
  dsInput: {
    label: 'PlayStation controller input',
    description: 'How the game reads your PlayStation controller. Auto suits most. Try SDL if yours isn’t found.',
  },
  dsTriggers: {
    label: 'Adaptive triggers',
    description: 'Makes DualSense triggers push back against your fingers. Strong feels like the PS5 version.',
  },
  dsHaptics: {
    label: 'Haptic feedback',
    description: 'Finer, more detailed DualSense vibration. Needs a USB cable.',
  },
  dsLightbar: { label: 'Light bar', description: 'The light on your controller. Game lets its color follow what happens on screen.' },
  left_stick_sensitivity: {
    label: 'Left stick sensitivity',
    description: 'How strongly the left stick reacts. Below 100%, you move slower even with the stick pushed all the way.',
  },
  left_stick_curve: {
    label: 'Left stick response',
    description: 'Quadratic makes small stick movements gentler, so it is easier to be precise.',
  },
  right_stick_sensitivity: {
    label: 'Right stick sensitivity',
    description: 'How strongly the right stick reacts. Below 100%, the camera turns slower even with the stick pushed all the way.',
  },
  right_stick_curve: {
    label: 'Right stick response',
    description: 'Quadratic makes small stick movements gentler, so it is easier to be precise.',
  },
  gameLanguage: { label: 'Game language', description: 'The language inside the game. The launcher has its own.' },
  skipIntro: { label: 'Skip intro videos', description: 'Skips the videos that play when the game starts.' },
  first_person: {
    label: 'First-person view',
    description: 'See the game through your character’s eyes, on foot and in vehicles. F7 switches while you play.',
  },
  first_person_fov: { label: 'First-person field of view' },
  steadierSound: {
    label: 'Steadier sound',
    description: 'Can help if the sound crackles. Prepares sound up to 150 ms early. Your own custom sound settings come first.',
  },
  weatherFix: {
    label: 'Dynamic weather fix',
    description: 'Try this if the weather gets stuck. Turn it off for the hurricane mission, or the mission may not move on.',
    tag: 'Beta',
  },
  rain_fix: {
    label: 'Rain fix override (F10)',
    description: 'You changed this in the F10 menu, and that choice is in use. Reset it to use Rain fix above.',
  },
  rainFix: {
    label: 'Rain fix',
    description:
      'Brings back rain that goes missing while you roam freely. Missions keep their own weather. You can also change this in the F10 menu.',
    tag: 'Beta',
  },
  ultimateEdition: { label: 'Ultimate Edition', description: 'Switch this on if you own this edition.' },
  viceCityPack: { label: 'Vice City Pack', description: 'Switch this on if you own this pack.' },
  language: { label: 'Language', description: 'The language of this launcher. The game has its own.' },
  uiScale: { label: 'Interface size', description: 'Makes everything in the launcher bigger or smaller.' },
  theme: { label: 'Theme', description: 'The colors of the launcher and the in-game menus.' },
  palette: { label: 'Palette Studio', description: 'Make your own colors for the launcher and the in-game menus.' },
  autoMinimize: { label: 'While playing', description: 'What the launcher does while you play. It comes back when you quit the game.' },
  rememberWindowState: { label: 'Remember window size', description: 'Opens the launcher at the size you last used.' },
  playtime: {
    label: 'Total playtime',
    description: 'How long you have played from this launcher, with menus and pauses.',
  },
  desktopShortcut: {
    label: 'Desktop shortcut',
    description: 'Puts an icon on your desktop that starts the game right away, without the launcher.',
  },
  version: { label: 'Version', description: 'See if there is a newer version, or go back to an older one.' },
  gameDir: { label: 'Game', description: 'The folder your game is in. It has game_scarlett_master.exe inside.' },
  larpExe: { label: 'Cider core' },
  dataDir: { label: 'Saves and settings' },
  cacheDir: { label: 'Shader cache', description: 'Where prepared shaders are kept. A fast SSD is best.' },
  bindings: {
    label: 'Key bindings file',
    description: 'Only for people with their own key file. Leave it empty to use the keys set in Controls.',
  },
  dlssPreset: {
    label: 'DLSS SR preset',
    description: 'Which DLSS AI model draws the picture. Some look sharper, others steadier. Leave it on Auto if unsure.',
  },
  dlssInt8: {
    label: 'DLSS INT8 acceleration',
    description:
      'Makes DLSS faster on RTX 20 and 30 cards, and lets them use DLSS Frame Generation without the unlocker. Performance is faster still but looks slightly worse.',
    impact: { GPU: 2 },
  },
  upscaler_sharpener: {
    label: 'Sharpening filter',
    description: 'How edges are sharpened. RCAS looks most natural, CAS brings out small details, and NIS is strongest on edges.',
  },
  frame_warp_reach: {
    label: 'Frame Warp reach',
    description: 'How far Frame Warp may move the picture at once. Above 1.9° the screen edges can blur.',
  },
  scaling_mode: { label: 'Render scale', description: 'How large the game is drawn when upscaling is TAAU.' },
  taa: { label: 'Temporal anti-aliasing', description: 'Smooths jagged edges by mixing several frames together.' },
  motion_blur_scale: { label: 'Motion blur strength' },
  asyncCompute: {
    label: 'Async compute',
    description:
      'Lets the graphics card do several jobs at once for more FPS. Turn it off if your graphics driver crashes.',
    impact: { GPU: 2 },
  },
  subrenderWorkers: {
    label: 'Rendering threads',
    description: 'How many processor threads get frames ready for the graphics card. Leave it on Auto unless you are testing.',
    impact: { CPU: 3 },
  },
  prepareMode: {
    label: 'Shader preparation',
    description:
      'How many shaders are made ready before the game starts. Full stutters least. Fast starts sooner but stutters more.',
  },
  lazyPipelines: {
    label: 'Compile shaders on demand',
    description: 'Starts the game sooner, but each new place stutters the first time you go there.',
  },
  missingFirst: {
    label: 'Load missing objects first',
    description:
      'In new areas, prepares objects you cannot see yet before extra versions of ones already on screen. Tested on a recorded session, not yet in the game.',
  },
  farPlants: {
    label: 'Steadier distant plants',
    description: 'Stops small groups of far trees and plants from vanishing for a moment. A few shaders are prepared again after you switch it.',
  },
  steadyLight: {
    label: 'Cleaner light behind movement',
    description: 'Removes the dark, speckled trail behind people and cars. Uses a little more of the graphics card.',
  },
  firstSpeed: {
    label: 'Cleaner shadows on still objects',
    description: 'Stops ray-traced sun shadows of fences and other still objects from breaking into dots while the camera moves.',
  },
  waterOrder: {
    label: 'Steadier water ripples',
    description: 'Stops foam and ripples on small areas of water from flickering.',
  },
  phoneExposure: {
    label: 'Steady brightness with the phone',
    description: 'Stops the picture from jumping brighter or darker when the phone comes up or goes away.',
  },
  waterGlass: {
    label: 'Clear glass underwater',
    description: 'Shows what is behind windows and other glass underwater instead of black.',
  },
  gpuCrashDiagnostics: {
    label: 'GPU crash diagnostics',
    description: 'Saves more detail for crash reports. Costs a little FPS.',
  },
  gpuCrashAuto: {
    label: 'Save crash details after a graphics error',
    description: 'If the graphics crash, the next few starts save a little extra detail. It stops after three starts without a crash.',
  },
  cardBudget: { label: 'VRAM limit', description: 'The most video memory the game may use, in MB. For 8 GB, type 8192. The lowest is 512. Leave it empty for Default.' },
  streamBudget: {
    label: 'Texture streaming budget',
    description: 'The most video memory for loading textures, in MB. For 4 GB, type 4096. The lowest is 512. Leave it empty for the best picture.',
  },
  keptMipsMb: { label: 'Texture cache', description: 'Extra video memory kept for textures. Leave it empty for Auto.' },
  mipBias: {
    label: 'Texture LOD bias',
    description: 'Below zero makes far textures sharper. Try -0.5 to -1.0. Too low and they sparkle.',
  },
  dstorageCacheGb: {
    label: 'DirectStorage cache size',
    description: 'Disk space for unpacked game files, so loading is faster.',
  },
  allowTearing: {
    label: 'Allow tearing',
    description:
      'With VSync off, shows each frame the moment it is ready, so controls feel quickest. G-SYNC and FreeSync need this.',
  },
  sync_interval: {
    label: 'Sync interval',
    description: 'With VSync on, 2 shows a new picture on every second screen refresh. It only sets your FPS when the frame rate limit is off.',
  },
  directional_shadow_quality: { label: 'Sun shadows' },
  global_illumination_quality: { label: 'Global illumination' },
  water_quality: { label: 'Water' },
  reflection_quality: { label: 'Reflections' },
  mirror_quality: { label: 'Mirrors' },
  particle_quality: { label: 'Particles' },
  tree_quality: { label: 'Trees' },
  grass_lod: { label: 'Grass distance' },
  lod_scale: { label: 'Object distance' },
  tex_lod_scale_global: { label: 'Texture distance' },
  texture_quality: { label: 'Engine texture quality' },
  local_shadow_quality: { label: 'Local light shadows' },
  volumetrics_quality: { label: 'Fog and light shafts' },
  experimental: {
    label: 'Engine overrides',
    description: 'Console settings nobody has tested on PC. They can break the picture.',
  },
  mfgUnlocker: { label: 'Frame generation unlocker DLL' },
  shaderReplace: { label: 'Shader replacements folder' },
  driverProfile: {
    label: 'NVIDIA driver profile',
    description:
      'Puts Cider’s suggested shader settings into your NVIDIA driver. Windows asks you to allow it.',
  },
}
