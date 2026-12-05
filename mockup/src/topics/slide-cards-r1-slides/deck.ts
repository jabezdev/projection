export const deckTitle = 'Sermon slides';
export const names = ['Title', 'Point 1: Grace', 'Psalm 23:1', 'Point 2: Rest', 'Illustration', 'Point 3: Goodness', 'Summary', 'Prayer'];
export const deck = Array.from({ length: 24 }, (_, i) => names[i] ?? `Slide ${i + 1}`);
