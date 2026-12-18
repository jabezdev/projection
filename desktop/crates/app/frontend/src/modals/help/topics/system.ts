import type { Topic } from '../helpTypes';

export const system: Topic[] = [
  { id: 'windows-setup', title: 'Recommended Windows settings', group: 'Setting up the computer', keywords: 'windows power sleep notifications scaling update defender high performance screensaver focus assist',
    body: [
      { ul: ['Power: choose the High performance plan, and set sleep and screen off to Never while plugged in.', 'Turn on Do not disturb (Focus assist) so pop-ups never appear on the projector.', 'Pause Windows Update and other installers on Saturday night, not Sunday morning.', 'Display scaling: any value works for the control window; the projector is best at 100 %.', 'Turn the screen saver off. PALTO keeps the computer awake while a screen is shown.'] },
    ] },
  { id: 'profiles-backups', title: 'Profiles, backups and updates', group: 'Setting up the computer', keywords: 'profile workspace room campus youth backup export restore update version rollback sync cloud',
    body: [
      { p: 'A profile is a separate set of services, songs, media, themes, Bibles and settings, for a room, campus or event. Settings, Profiles lists them. Switching restarts PALTO, and is refused while a screen is shown.' },
      { p: 'Settings, System exports a backup and opens the backups folder. PALTO also keeps weekly automatic backups.' },
      { p: 'Updates download in the background and never install while a screen is shown. Settings, System can go back to a saved earlier version.' },
    ] },
  { id: 'accessibility', title: 'Keyboard, touch and screen readers', group: 'Setting up the computer', keywords: 'accessibility keyboard tab focus screen reader narrator nvda contrast motion zoom touch large text',
    body: [
      { ul: ['Everything in the control window can be reached with Tab and Shift+Tab, and activated with Enter or Space. Dialogs keep focus inside and close with Esc.', 'Skip to the three columns with Ctrl+1, Ctrl+2 and Ctrl+3: service, slides, screens.', 'Screen readers announce what goes on air, such as Live: Amazing Grace, verse 1.', 'Settings, Interface has zoom from 80 % to 200 %, touch-friendly sizes, reduced motion and higher contrast.'] },
    ] },
];
