import type { Topic } from '../helpTypes';

export const gettingStarted: Topic[] = [
  { id: 'first-service', title: 'Your first service', group: 'Getting started', keywords: 'begin start sample demo practice rehearse tutorial',
    body: [
      { p: 'PALTO opens a sample service the first time, so you can practise before anything is on a screen. The left column is the service, the middle column shows the slides of the selected item, and the right column holds the projection and confidence screens.' },
      { h: 'Try it' },
      { ul: ['Click an item in the left column to select it. Its slides appear in the middle.', 'Click a lyric line in the middle column. It goes on air at once, and the line turns orange.', 'Press Page Down, Space or the right arrow for the next line. Page Up or the left arrow goes back.', 'Press B for black, L for the logo, C to clear the text. Press the same key again to bring things back.', 'Press Show on Projection in the right column only when the projector is connected and you are ready.'] },
      { h: 'Practise safely' },
      { p: 'Nothing reaches the room until you press Show on Projection. To rehearse with your own songs without touching the real library, make a Practice profile in Settings, Profiles. A profile is a separate set of songs, services and settings.' },
    ] },
  { id: 'service', title: 'Building a service', group: 'Getting started', keywords: 'rundown schedule insert section song bible media template order',
    body: [
      { p: 'The left column is the order of service. Use the plus between items to add a song, a Bible passage, a video, an image, a text slide or a camera. Drag an item to move it. Sections group items, such as Worship and Message.' },
      { ul: ['Ctrl+K searches songs and media from anywhere.', 'Ctrl+B looks up a Bible verse and shows it.', 'Ctrl+Z undoes the last change and Ctrl+Y brings it back, as many times as you need.', 'The service menu at the top saves a service as a template, so next week starts from the same order.'] },
      { p: 'Changes save by themselves. Closing PALTO waits for the last save to finish.' },
    ] },
  { id: 'songs-bible', title: 'Songs, Bible and media', group: 'Getting started', keywords: 'library import lyrics scripture verse translation video audio image presentation pdf',
    body: [
      { p: 'Open the Library from the bottom of the left column. Songs, videos, images, audio and slides live there. Import files with the Import button; PALTO keeps a copy, so the original can move.' },
      { p: 'The Bible dialog (Ctrl+B) has the King James Version and the Ang Dating Biblia built in. Other Bibles can be imported in Settings, Bible. Type a reference such as John 3:16 and press Enter.' },
      { p: 'Audio items play as background music under whatever comes next. Stop them with F4 or the music controls in the right column.' },
    ] },
];
