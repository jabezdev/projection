import type { Topic } from '../helpTypes';

export const troubleshooting: Topic[] = [
  { id: 'no-picture', title: 'Nothing shows on the projector', group: 'When something is wrong', keywords: 'black screen blank no image display not found hdmi cable wrong monitor',
    body: [
      { ul: ['Press Show on Projection in the right column. Screens start hidden.', 'Check the cable, then Windows Display settings: choose Extend these displays.', 'Use the screen button next to Projection and pick the projector. The display numbers can change when a cable is replugged.', 'If the screen shows black, press B or Escape: black or logo may be on.'] },
    ] },
  { id: 'video-stutters', title: 'Video stutters or looks wrong', group: 'When something is wrong', keywords: 'video lag stutter slow decoding hardware gpu codec playback frames',
    body: [
      { ul: ['Open Settings, System and check Video decoding. Hardware decoding is faster on most computers; if the picture glitches, choose Software.', 'Close other programs, especially browsers with many tabs.', 'Convert very large videos (4K, 60 frames per second) to 1080p before the service.', 'Run the system check again from Settings, System: it lists what PALTO found and what to change.'] },
    ] },
  { id: 'no-sound', title: 'No sound or the wrong speakers', group: 'When something is wrong', keywords: 'audio hdmi speakers device volume mute mixer master',
    body: [
      { ul: ['PALTO plays through the Windows default output. Change it in Windows Sound settings, then restart PALTO.', 'Check the master volume and the music volume in the right column.', 'An HDMI display carries sound too. If the projector has no speakers, switch the default output back to the mixer.'] },
    ] },
  { id: 'phone-cannot-connect', title: 'The phone cannot connect', group: 'When something is wrong', keywords: 'remote wifi firewall address palto.local qr guest network',
    body: [
      { ul: ['The phone and the computer must be on the same network. Guest Wi-Fi often blocks this.', 'Allow PALTO through the Windows firewall when asked, on private networks.', 'If palto.local does not open, use the numbered address shown in Settings, Remote.', 'Pairing codes last a minute. Press Pair again for a new one.'] },
    ] },
  { id: 'problem-startup', title: 'A message appeared at startup', group: 'When something is wrong', keywords: 'startup notice reset settings unreadable crash recovery log file antivirus disk full',
    body: [
      { p: 'If a settings file could not be read, PALTO starts with the defaults and keeps the unreadable file next to it, so nothing is lost. The message says which file and what to check.' },
      { ul: ['After a crash, PALTO offers the service you were running.', 'If an antivirus blocks PALTO, allow the program and its data folder.', 'If the disk is full, free space before the service: saving and copying media need room.', 'Settings, System has Open log folder. Send the newest log to whoever supports you.'] },
    ] },
];
