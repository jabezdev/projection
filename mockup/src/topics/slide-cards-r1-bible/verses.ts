export const reference = 'Psalm 23:1–6';
export const translation = 'KJV';
export const verses = [
  'The LORD is my shepherd; I shall not want.',
  'He maketh me to lie down in green pastures: he leadeth me beside the still waters.',
  'He restoreth my soul: he leadeth me in the paths of righteousness for his name’s sake.',
  'Yea, though I walk through the valley of the shadow of death, I will fear no evil: for thou art with me; thy rod and thy staff they comfort me.',
  'Thou preparest a table before me in the presence of mine enemies: thou anointest my head with oil; my cup runneth over.',
  'Surely goodness and mercy shall follow me all the days of my life: and I will dwell in the house of the LORD for ever.',
];
export const slides = verses.flatMap((text, i) => i === 3
  ? [{ v: '4a', text: text.slice(0, 74) + '…' }, { v: '4b', text: '…' + text.slice(74) }]
  : [{ v: String(i + 1), text }]);
