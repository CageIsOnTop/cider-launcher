import { getLanguage, t } from './i18n'

// The native launcher sends these formatted status strings over IPC. Localize
// known messages for display only; the diagnostic log still receives the original.
const formattedMessages: readonly [RegExp, string][] = [
  [/^Windows Security found a threat in this download\. Nothing was added\. \((.+)\)$/, 'Windows Security found a threat in this download. Nothing was added. ({0})'],
  [/^Another mod already brings this file: (.+)$/, 'Another mod already brings this file: {0}'],
  [/^Cider could not resolve the import (\S+) \(0xC0000409\)\. See launcher\.log for details\.$/, 'Cider could not resolve the import {0} (0xC0000409). See launcher.log for details.'],
  [/^containers\s+scanning for shaders \(files scanned: (\d+), unique shaders: (\d+), processed: (\d+)\)$/i, '{0} files looked at · {1} shaders found · {2} done'],
  [/^Your processor is too old for this version of Cider \(it needs x86-64-v3\)\. Missing: ([A-Z0-9., ]+)\.$/, 'Your processor is too old for this version of Cider (it needs x86-64-v3). Missing: {0}.'],
  [/^You set the size: up to (\d+) GB\.$/, 'You set the size: up to {0} GB.'],
  [/^Your pagefile is small \(up to (\d+) GB\)\. When it is full, the game or preparing shaders can crash with 0xC0000005 \/ 0xC0000409\.$/, 'Your pagefile is small (up to {0} GB). When it is full, the game or preparing shaders can crash with 0xC0000005 / 0xC0000409.'],
  [/^Version ([\d.]+)\. That is older than ([\d.]+)\. Update it for DLSS 4 and Frame Generation, and for fewer graphics errors\.$/, 'Version {0}. That is older than {1}. Update it for DLSS 4 and Frame Generation, and for fewer graphics errors.'],
  [/^Version ([\d.]+)\.$/, 'Version {0}.'],
  [/^Right for your (\d+) GB: (.+)\.$/, 'Right for your {0} GB: {1}.'],
  [/^Better for your (\d+) GB: (.+)\.$/, 'Better for your {0} GB: {1}.'],
  [/^Your copy of the game is missing: (.+)\. Copy the game again\.$/, 'Your copy of the game is missing: {0}. Copy the game again.'],
  [/^(.+) running: it can swap triggers and bumpers or send each button twice\. Close it while playing \(Cider reads Xbox, PlayStation and most pads directly\)\.$/, '{0} running: it can swap triggers and bumpers or send each button twice. Close it while playing (Cider reads Xbox, PlayStation and most pads directly).'],
  [/^(.+) is running\. Its overlay can crash Frame Generation or cost frames\. Close it if something goes wrong\.$/, '{0} is running. Its overlay can crash Frame Generation or cost frames. Close it if something goes wrong.'],
  [/\b(\d+) GB RAM: the game needs 16 GB or more\. Let Windows manage the pagefile and close other programs\./, '{0} GB RAM: the game needs 16 GB or more. Let Windows manage the pagefile and close other programs.'],
  [/\b(\d+) GB RAM\./, '{0} GB RAM.'],
  [/Just (\d+) GB is free on the drive with the shader cache\. Keep 20 GB or more free\.$/, 'Just {0} GB is free on the drive with the shader cache. Keep 20 GB or more free.'],
  [/\bThe drive with the shader cache has (\d+) GB free\.$/, 'The drive with the shader cache has {0} GB free.'],
  [/^Memory channels: (\d+) memory sticks in (\d+) channels\.$/, 'Memory channels: {0} memory sticks in {1} channels.'],
  [/^(\d+) memory sticks share channel ([A-D0-9])\. Your motherboard's manual shows the slots for two channels, which is faster\.$/, '{0} memory sticks share channel {1}. Your motherboard\'s manual shows the slots for two channels, which is faster.'],
  [/^Fetching checksums for v([^\s]+)…$/, 'Fetching checksums for v{0}…'],
  [/^Downloading Cider v([^\s]+)…$/, 'Downloading Cider v{0}…'],
  [/^Installing Cider v([^\s]+)…$/, 'Installing Cider v{0}…'],
  // As `updater.rs` sends it: an ASCII hyphen and three dots.
  [/^Installed v([^\s]+) - restarting Cider\.\.\.$/, 'Updated to v{0} — restarting Cider…'],
  [/^Verifying (.+)$/, 'Verifying {0}'],
  [/^System managed, but only ([\d.]+) GB free on (.+?) — Windows needs ~20 GB free to grow the pagefile or the game can crash with os error 1455\.$/, "System managed, but only {0} GB free on {1} — Windows needs ~20 GB free to grow the pagefile or the game can crash with os error 1455."],
  [/^Your pagefile is small \(up to (\d+) GB, for ~(\d+) GB of memory in all\)\. When it is full, the game or preparing shaders can crash with os error 1455 \/ 0xC0000409\.$/, "Your pagefile is small (up to {0} GB, for ~{1} GB of memory in all). When it is full, the game or preparing shaders can crash with os error 1455 / 0xC0000409."],
  [/^(\d+) file\(s\) in shader-replace belong to the Victory \/ ReVictory shader pack \(\.shader-pack-version\)\. That pack is built differently and can make objects disappear or turn the 3D world black\.$/, "{0} file(s) in shader-replace belong to the Victory / ReVictory shader pack (.shader-pack-version). That pack is built differently and can make objects disappear or turn the 3D world black."],
  [/^(\d+) file\(s\) in shader-replace are not from Cider, (\d+) of them shaders \(\.dxil\)\. Shaders of other projects \(Victory, LarpCity and others\) can make objects disappear or turn the 3D world black\.$/, "{0} file(s) in shader-replace are not from Cider, {1} of them shaders (.dxil). Shaders of other projects (Victory, LarpCity and others) can make objects disappear or turn the 3D world black."],
  [/^Found (\d+) unrecognized extra file\(s\) in shader-replace\. Clean them so only Cider's shipped shaders remain\.$/, "Found {0} unrecognized extra file(s) in shader-replace. Clean them so only Cider's shipped shaders remain."],
  [/^Clean \((\d+) Cider shader files, no foreign shader packs\)\.$/, "Clean ({0} Cider shader files, no foreign shader packs)."],
  [/^(\d+) file\(s\) that are not from Cider were removed from shader-replace\. If something looks wrong, run Prepare Shaders once\.$/, "{0} file(s) that are not from Cider were removed from shader-replace. If something looks wrong, run Prepare Shaders once."],
  [/^About ([\d.]+) GB, estimated from the files the driver opened for Cider\. A very large cache makes starting the game slower\. To clear the cache of all games, set Shader Cache Size to Off in the NVIDIA app under Graphics, restart Windows and follow NVIDIA's guide "Deleting NVIDIA Shader Cache files"\.$/, "About {0} GB, estimated from the files the driver opened for Cider. A very large cache makes starting the game slower. To clear the cache of all games, set Shader Cache Size to Off in the NVIDIA app under Graphics, restart Windows and follow NVIDIA's guide \"Deleting NVIDIA Shader Cache files\"."],
  // A file name only. `Downloading x: cause` is an updater error chain, not a progress line.
  [/^Downloading ([^:]+)$/, "Downloading {0}"],
  [/^The file (.+) is not the right one for (.+) \(SHA-256\)$/, "The file {0} is not the right one for {1} (SHA-256)"],
  [/^The download of (.+) is not the right file \(SHA-256\)\. Expected (.+), received (.+)$/, "The download of {0} is not the right file (SHA-256). Expected {1}, received {2}"],
  // PC Setup: reviewed pagefile and DXR rows.
  [/^Windows manages the size, but only ([\d.]+) GB is free on ([A-Z]:)\. It needs about 20 GB, or the game can crash with os error 1455\.$/, 'Windows manages the size, but only {0} GB is free on {1}. It needs about 20 GB, or the game can crash with os error 1455.'],
  [/^Windows will manage a pagefile on ([A-Z]:)\. Restart Windows to finish\.$/, 'Windows will manage a pagefile on {0}. Restart Windows to finish.'],
  [/^After the restart, Windows did not use the pagefile on ([A-Z]:)\. Make sure that drive is connected, or press Restore previous\.$/, 'After the restart, Windows did not use the pagefile on {0}. Make sure that drive is connected, or press Restore previous.'],
  [/^Ray tracing \(DXR\) tier ([\d.]+) on (.+)\.$/, 'Ray tracing (DXR) tier {0} on {1}.'],
  [/^This check failed \((adapter|device|feature query): 0x([0-9A-F]{8})\)\.$/, 'This check failed ({0}: 0x{1}).'],
  [/^(.+) reports DXR tier ([\d.]+) to Cider\. Its lighting needs tier 1\.1\.$/, '{0} reports DXR tier {1} to Cider. Its lighting needs tier 1.1.'],
  [/^(.+) reports no DXR support to Cider\. Its lighting needs tier 1\.1\.$/, '{0} reports no DXR support to Cider. Its lighting needs tier 1.1.'],
  [/^The NVIDIA profile "(.+)" switches ray tracing \(DXR\) off for (.+), so the game cannot use it\.$/, 'The NVIDIA profile "{0}" switches ray tracing (DXR) off for {1}, so the game cannot use it.'],
  [/^One of NVIDIA's own profiles switches ray tracing \(DXR\) off for (.+), so the game cannot use it\.$/, 'One of NVIDIA\'s own profiles switches ray tracing (DXR) off for {0}, so the game cannot use it.'],
  [/^NVIDIA's settings for all programs switch ray tracing \(DXR\) off, also for (.+), so the game cannot use it\.$/, 'NVIDIA\'s settings for all programs switch ray tracing (DXR) off, also for {0}, so the game cannot use it.'],
  [/^Choose a \.(ini|dll) file that is there$/, 'Choose a .{0} file that is there'],
  [/^This folder cannot hold your saves\. Choose a data folder with a normal saves folder in it: (.+)$/, 'This folder cannot hold your saves. Choose a data folder with a normal saves folder in it: {0}'],
  [/^These saves cannot be used: (.+)\. Choose another backup\.$/, 'These saves cannot be used: {0}. Choose another backup.'],
  [/^There are no story saves in (.+)$/, 'There are no story saves in {0}'],
  [/^Cider cannot write to the folder (.+)\.$/, 'Cider cannot write to the folder {0}.'],
  [/^(?:Backing up saves before installing the update: )?There is no space left on the drive that holds (.+)\. Make some room there and update again\.$/, 'There is no space left on the drive that holds {0}. Make some room there and update again.'],
  [/^(.+) was not replaced\. The saves in use must be in a normal folder\.$/, '{0} was not replaced. The saves in use must be in a normal folder.'],
  [/^Imported (\d+) save files\./, 'Imported {0} save files.'],
  [/ Your previous Cider saves were kept in (.+)\.$/, ' Your previous Cider saves were kept in {0}.'],
]

export function backendText(source: string): string {
  // Keep the launcher's initial label in every language until the scan reports counters.
  if (/^containers\s+scanning for shaders$/i.test(source)) {
    return t('Looking through the game\'s shaders. The first time takes about 1–2 minutes…')
  }
  if (getLanguage() === 'en') return source
  // These notices combine the same translated cause and steps as the Play card.
  if (/^(?:RivaTuner Statistics Server \(RTSS\) |The game once waited 20 seconds or more for the graphics card\.|The game probably waited too long for a frame or for a shader\.|The game crashed inside the NVIDIA driver, ).*\n/.test(source)) {
    return source.split('\n').map(line => t(line)).join('\n')
  }
  const conflict = /^This cider\.exe belongs to another installation\. Select (.+)\.$/.exec(source)
  if (conflict) return t('This cider.exe belongs to another installation. Select {0}.', conflict[1])
  const script = /^Missing or linked launcher script: (.+)$/.exec(source)
  if (script) return t('Missing or linked launcher script: {0}', script[1])
  const widePack = /^(?:Warning: )?shader-replace matches launcher build (\S+) \(9-bit wide-tile format\)\. The selected cider\.exe (.+)$/.exec(source)
  if (widePack) {
    const other = /^is (.+?)\. Mixing tile formats across releases /.exec(widePack[2])
    if (other) return t('shader-replace uses 9-bit tiles (build {0}). The selected cider.exe is {1}. Mixing formats causes horizontal shadow striping and broken lighting. Use both from the same release.', widePack[1], other[1])
    if (widePack[2].startsWith('has no matching release stamp (custom/dev build).')) return t('shader-replace uses 9-bit tiles (build {0}). This custom/dev cider.exe has no matching stamp. Builds based on v0.8.1 or older cause horizontal shadow striping. If lighting looks wrong, restore the official cider.exe from this release.', widePack[1])
  }
  const incomplete = /^Incomplete bundled shader pack \((\d+) missing\) in (.+)\. This is the shader-replace folder next to the selected cider\.exe: .*Missing files: (.+)$/.exec(source)
  if (incomplete) return t('Incomplete bundled shader pack ({0} missing) in {1}. Restore the matching pack or select the new cider.exe in Settings → Launcher → Folders → Cider core. Missing files: {2}', incomplete[1], incomplete[2], incomplete[3])
  const oldShaders = /^(?:Warning: )?The selected shader folder (.+) holds files from an older Cider release\. This version cannot start with them, and reinstalling does not change the setting\. (.+)$/s.exec(source)
  if (oldShaders) return t('The selected shader folder {0} holds files from an older Cider release. This version cannot start with them, and reinstalling does not change the setting.', oldShaders[1]) + ' ' + t(oldShaders[2])
  const override = /^The environment variable LARP_SHADER_REPLACE selects the shader folder (.+)\. Remove the variable and restart Cider to use the bundled shaders\.$/s.exec(source)
  if (override) return t('The environment variable LARP_SHADER_REPLACE selects the shader folder {0}. Remove the variable and restart Cider to use the bundled shaders.', override[1])
  const foreign = /^Warning: (\d+) file\(s\) in shader-replace are not from Cider(.*?)\. They can make .*open System → Health → Remove foreign shaders\.$/.exec(source)
  if (foreign) return t('Warning: {0} file(s) in shader-replace are not from Cider{1}. They can make objects disappear or turn the 3D world black. To remove them, open System → Health → Remove foreign shaders.', foreign[1], foreign[2])
  const memory = /^RAM (.+?), swap (.+?), free cache space (.+)$/.exec(source)
  if (memory) return t('RAM {0}, swap {1}, free cache space {2}', memory[1], memory[2], memory[3])
  const gpu = /^(\d+) graphics card\(s\): (.+)\. Which one the game uses was not checked\.$/.exec(source)
  if (gpu) return t('{0} graphics card(s): {1}. Which one the game uses was not checked.', gpu[1], gpu[2])
  // The expected directory can contain parentheses and is only shown here.
  const missingShaders = /^Missing 'shader-replace' folder next to cider\.exe \((.+)\)\. Extract the full cider-win64\.zip archive \(including the shader-replace folder\) into one folder, not just the \.exe files\.$/.exec(source)
  if (missingShaders) {
    return t('Missing shader-replace folder next to cider.exe. Extract the full cider-win64.zip archive (including shader-replace) into one folder.') + ' (' + missingShaders[1] + ')'
  }
  const singleKey = /^([A-Za-z0-9_]+) accepts only one key\. Remove extra bindings before saving\.$/.exec(source)
  if (singleKey) return t('{0}: {1}', singleKey[1], t('This action can only have one key.'))
  if (/^.+ is damaged or not a program\. Make sure the right game folder is selected\.$/.test(source)) {
    return t('The game\'s program file could not be read. Make sure the right folder is selected.')
  }
  if (source.endsWith(' · AMD Radeon (Experimental)')) {
    return source.replace(/AMD Radeon \(Experimental\)$/, () => t('AMD Radeon (Experimental)'))
  }
  const download = /^Could not download (.+)\. (HTTP error (\d{3})\.|Certificate verification failed\.|Connection timed out\.|DNS lookup failed\.|Connection failed\.|Network request failed\.)$/.exec(source)
  if (download) {
    const reason = download[3] ? t('HTTP error {0}.', download[3]) : t(download[2])
    return t('Could not download {0}. {1}', download[1], reason)
  }
  const missingReport = /^(.+)\. The run folder has the details, in runner-errors\.log\.$/s.exec(source)
  if (missingReport) {
    const failure = /^VIrage failed \((.+)\)$/.exec(missingReport[1])
    const detail = failure ? t('VIrage failed ({0})', failure[1]) : t(missingReport[1])
    return t('{0}. The run folder has the details, in runner-errors.log.', detail)
  }
  let text = t(source)
  for (const [pattern, template] of formattedMessages) {
    text = text.replace(pattern, (_full, ...args: unknown[]) => {
      const values = args.slice(0, -2).map(String)
      if (template.startsWith('Better for your ') || template.startsWith('Right for your ')) {
        values[1] = t(values[1])
      }
      // The stage of a failed DXR query is a fixed word.
      if (template.startsWith('This check failed (')) values[0] = t(values[0])
      return t(template, ...values)
    })
  }
  return text
}
