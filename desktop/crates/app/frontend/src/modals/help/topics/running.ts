import type { Topic } from '../helpTypes';

export const running: Topic[] = [
  { id: 'on-air', title: 'Putting things on air', group: 'During the service', keywords: 'live black logo clear freeze escape layers restore tally',
    body: [
      { p: 'Clicking a slide puts it on air. The right column shows what the projection and confidence screens show now. Orange means on air.' },
      { ul: ['Black, Logo and Clear are toggles: press once to hide, again to bring back.', 'F1 clears everything. Shift+F1 restores what you cleared.', 'F2 clears the text only, F3 the background, F4 the audio, F5 messages and F6 graphics.', 'F8 freezes both screens on the picture they show now, so you can change things unseen. Press F8 again to release.', 'Escape toggles live, the same as Show and Hide on the screens.'] },
      { p: 'If something goes wrong, press F1. The room goes clear and you can sort it out calmly.' },
    ] },
  { id: 'screens', title: 'Projector and confidence screen', group: 'During the service', keywords: 'display monitor hdmi extend resolution scaling stage timer message',
    body: [
      { p: 'The projection screen is for the congregation. The confidence screen faces the stage and shows the current line, the next line and the clock.' },
      { ul: ['Use the screen button next to each screen in the right column to choose its display.', 'Show and Hide put each screen on or off its display.', 'The stage timer and messages are in the right column too. Messages appear on the confidence screen only.', 'Plug in or unplug a display at any time. PALTO keeps the screen assignments it saved.'] },
      { p: 'The control window can be larger or smaller without changing the screens: Settings, Interface, or Ctrl and + or −.' },
    ] },
  { id: 'remote', title: 'Phone remote', group: 'During the service', keywords: 'phone qr pairing wifi network remote control osc stream deck midi clicker',
    body: [
      { p: 'Turn on the phone remote in Settings, Remote. Scan the code with a phone on the same Wi-Fi, then enter the pairing code shown on the computer. The phone can step through the service and clear the screens.' },
      { p: 'Clickers send Page Up and Page Down, and work without any setup. MIDI controllers and Stream Decks are bound in Settings, Controls: press Add, then the key or pad.' },
    ] },
];
