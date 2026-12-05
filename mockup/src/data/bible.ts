export type Book = { en: string; tl: string; chapters: number; nt: boolean; short: string };

const raw: [string, string, number][] = [
  ['Genesis','Genesis',50],
  ['Exodus','Exodo',40],
  ['Leviticus','Levitico',27],
  ['Numbers','Mga Bilang',36],
  ['Deuteronomy','Deuteronomio',34],
  ['Joshua','Josue',24],
  ['Judges','Mga Hukom',21],
  ['Ruth','Ruth',4],
  ['1 Samuel','1 Samuel',31],
  ['2 Samuel','2 Samuel',24],
  ['1 Kings','1 Mga Hari',22],
  ['2 Kings','2 Mga Hari',25],
  ['1 Chronicles','1 Mga Cronica',29],
  ['2 Chronicles','2 Mga Cronica',36],
  ['Ezra','Ezra',10],
  ['Nehemiah','Nehemias',13],
  ['Esther','Esther',10],
  ['Job','Job',42],
  ['Psalms','Mga Awit',150],
  ['Proverbs','Mga Kawikaan',31],
  ['Ecclesiastes','Eclesiastes',12],
  ['Song of Solomon','Ang Awit ng mga Awit',8],
  ['Isaiah','Isaias',66],
  ['Jeremiah','Jeremias',52],
  ['Lamentations','Mga Panaghoy',5],
  ['Ezekiel','Ezekiel',48],
  ['Daniel','Daniel',12],
  ['Hosea','Oseas',14],
  ['Joel','Joel',3],
  ['Amos','Amos',9],
  ['Obadiah','Obadias',1],
  ['Jonah','Jonas',4],
  ['Micah','Mikas',7],
  ['Nahum','Nahum',3],
  ['Habakkuk','Habacuc',3],
  ['Zephaniah','Sofonias',3],
  ['Haggai','Hagai',2],
  ['Zechariah','Zacarias',14],
  ['Malachi','Malakias',4],
  ['Matthew','Mateo',28],
  ['Mark','Marcos',16],
  ['Luke','Lucas',24],
  ['John','Juan',21],
  ['Acts','Mga Gawa',28],
  ['Romans','Mga Taga-Roma',16],
  ['1 Corinthians','1 Mga Taga-Corinto',16],
  ['2 Corinthians','2 Mga Taga-Corinto',13],
  ['Galatians','Mga Taga-Galacia',6],
  ['Ephesians','Mga Taga-Efeso',6],
  ['Philippians','Mga Taga-Filipos',4],
  ['Colossians','Mga Taga-Colosas',4],
  ['1 Thessalonians','1 Mga Taga-Tesalonica',5],
  ['2 Thessalonians','2 Mga Taga-Tesalonica',3],
  ['1 Timothy','1 Kay Timoteo',6],
  ['2 Timothy','2 Kay Timoteo',4],
  ['Titus','Kay Tito',3],
  ['Philemon','Kay Filemon',1],
  ['Hebrews','Mga Hebreo',13],
  ['James','Santiago',5],
  ['1 Peter','1 Pedro',5],
  ['2 Peter','2 Pedro',3],
  ['1 John','1 Juan',5],
  ['2 John','2 Juan',1],
  ['3 John','3 Juan',1],
  ['Jude','Judas',1],
  ['Revelation','Apocalipsis',22],
];

export const books: Book[] = raw.map(([en, tl, chapters], i) => ({ en, tl, chapters, nt: i >= 39, short: en.replace(/^(\d) /, '$1').slice(0, en.startsWith('Ph') || en.startsWith('Ju') ? 4 : 3) }));

export const translations = [
  { id: 'KJV', name: 'King James Version' },
  { id: 'ADB', name: 'Ang Dating Biblia 1905' },
];

const known: Record<string, string[]> = {
  'KJV John 3': [
    'There was a man of the Pharisees, named Nicodemus, a ruler of the Jews:',
    'The same came to Jesus by night, and said unto him, Rabbi, we know that thou art a teacher come from God.',
    'Jesus answered and said unto him, Verily, verily, I say unto thee, Except a man be born again, he cannot see the kingdom of God.',
    'Nicodemus saith unto him, How can a man be born when he is old?',
    'Jesus answered, Verily, verily, I say unto thee, Except a man be born of water and of the Spirit, he cannot enter into the kingdom of God.',
    'That which is born of the flesh is flesh; and that which is born of the Spirit is spirit.',
    'Marvel not that I said unto thee, Ye must be born again.',
    'The wind bloweth where it listeth, and thou hearest the sound thereof, but canst not tell whence it cometh, and whither it goeth: so is every one that is born of the Spirit.',
    'Nicodemus answered and said unto him, How can these things be?',
    'Jesus answered and said unto him, Art thou a master of Israel, and knowest not these things?',
    'Verily, verily, I say unto thee, We speak that we do know, and testify that we have seen; and ye receive not our witness.',
    'If I have told you earthly things, and ye believe not, how shall ye believe, if I tell you of heavenly things?',
    'And no man hath ascended up to heaven, but he that came down from heaven, even the Son of man which is in heaven.',
    'And as Moses lifted up the serpent in the wilderness, even so must the Son of man be lifted up:',
    'That whosoever believeth in him should not perish, but have eternal life.',
    'For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.',
    'For God sent not his Son into the world to condemn the world; but that the world through him might be saved.',
    'He that believeth on him is not condemned: but he that believeth not is condemned already.',
  ],
  'ADB John 3': [],
  'KJV Psalms 23': [
    'The LORD is my shepherd; I shall not want.',
    'He maketh me to lie down in green pastures: he leadeth me beside the still waters.',
    'He restoreth my soul: he leadeth me in the paths of righteousness for his name\'s sake.',
    'Yea, though I walk through the valley of the shadow of death, I will fear no evil: for thou art with me; thy rod and thy staff they comfort me.',
    'Thou preparest a table before me in the presence of mine enemies: thou anointest my head with oil; my cup runneth over.',
    'Surely goodness and mercy shall follow me all the days of my life: and I will dwell in the house of the LORD for ever.',
  ],
  'ADB Psalms 23': [
    'Ang Panginoon ay aking pastor; hindi ako mangangailangan.',
    'Kaniyang pinahihiga ako sa sariwang pastulan: inaakay niya ako sa siping ng mga tubig na pahingahan.',
  ],
};
known['ADB John 3'][15] = "Sapagka't gayon na lamang ang pagsinta ng Dios sa sanglibutan, na ibinigay niya ang kaniyang bugtong na Anak, upang ang sinomang sa kaniya'y sumampalataya ay huwag mapahamak, kundi magkaroon ng buhay na walang hanggan.";
known['ADB John 3'][16] = "Sapagka't hindi sinugo ng Dios ang Anak sa sanglibutan upang hatulan ang sanglibutan; kundi upang ang sanglibutan ay maligtas sa pamamagitan niya.";

const famous: [string, number, number, string][] = [
  ['Genesis', 1, 1, 'In the beginning God created the heaven and the earth.'],
  ['Proverbs', 3, 5, 'Trust in the LORD with all thine heart; and lean not unto thine own understanding.'],
  ['Proverbs', 3, 6, 'In all thy ways acknowledge him, and he shall direct thy paths.'],
  ['Isaiah', 40, 31, 'But they that wait upon the LORD shall renew their strength; they shall mount up with wings as eagles; they shall run, and not be weary; and they shall walk, and not faint.'],
  ['Jeremiah', 29, 11, 'For I know the thoughts that I think toward you, saith the LORD, thoughts of peace, and not of evil, to give you an expected end.'],
  ['Matthew', 11, 28, 'Come unto me, all ye that labour and are heavy laden, and I will give you rest.'],
  ['Matthew', 6, 33, 'But seek ye first the kingdom of God, and his righteousness; and all these things shall be added unto you.'],
  ['Romans', 8, 28, 'And we know that all things work together for good to them that love God, to them who are the called according to his purpose.'],
  ['Romans', 12, 2, 'And be not conformed to this world: but be ye transformed by the renewing of your mind.'],
  ['Philippians', 4, 13, 'I can do all things through Christ which strengtheneth me.'],
  ['Hebrews', 11, 1, 'Now faith is the substance of things hoped for, the evidence of things not seen.'],
  ['Lamentations', 3, 23, 'They are new every morning: great is thy faithfulness.'],
];
for (const [book, chapter, verse, line] of famous) (known[`KJV ${book} ${chapter}`] ??= [])[verse - 1] = line;

export const verseCount = (book: number, chapter: number) => books[book].en === 'Psalms' && chapter === 23 ? 6 : books[book].en === 'John' && chapter === 3 ? 36 : 20 + ((book * 7 + chapter * 3) % 17);

export function verseText(book: number, chapter: number, verse: number, translation = 'KJV') {
  return known[`${translation} ${books[book].en} ${chapter}`]?.[verse - 1] ?? `(${translation}) ${books[book].en} ${chapter}:${verse} — verse text goes here, about one or two lines long.`;
}

const aliases: Record<string, string> = { jn: 'John', juan: 'John', ps: 'Psalms', psalm: 'Psalms', awit: 'Psalms', 'mga awit': 'Psalms', rom: 'Romans', gen: 'Genesis' };

export function findBook(text: string) {
  const t = text.trim().toLowerCase();
  if (!t) return -1;
  const alias = aliases[t];
  if (alias) return books.findIndex(b => b.en === alias);
  return books.findIndex(b => b.en.toLowerCase().startsWith(t) || b.tl.toLowerCase().startsWith(t));
}

export function matchBooks(text: string) {
  const t = text.trim().toLowerCase();
  if (!t) return [];
  const alias = aliases[t];
  return books.map((b, i) => ({ b, i })).filter(({ b }) => b.en === alias || b.en.toLowerCase().startsWith(t) || b.tl.toLowerCase().startsWith(t) || b.tl.toLowerCase().replace(/^mga /, '').startsWith(t)).map(x => x.i);
}

export type Ref = { book: number; chapter: number; from: number; to: number };

export function parseRef(text: string): Ref | null {
  const m = text.trim().match(/^(\d?\s*[a-zA-Z ]+?)\s*(\d+)(?:\s*[:.]\s*(\d+)(?:\s*-\s*(\d+))?)?$/);
  if (!m) return null;
  const book = findBook(m[1]);
  if (book < 0) return null;
  const chapter = Math.min(Number(m[2]), books[book].chapters);
  const from = Number(m[3] ?? 1);
  return { book, chapter, from, to: Math.max(from, Number(m[4] ?? m[3] ?? from)) };
}

export const refLabel = (r: Ref) => `${books[r.book].en} ${r.chapter}:${r.from}${r.to > r.from ? `–${r.to}` : ''}`;

export function searchWords(text: string) {
  const words = text.toLowerCase().split(/\s+/).filter(w => w.length > 2);
  if (!words.length) return [];
  return Object.entries(known).filter(([k]) => k.startsWith('KJV')).flatMap(([k, verses]) => {
    const [, name, ch] = k.match(/^KJV (.+) (\d+)$/)!;
    const book = books.findIndex(b => b.en === name);
    return verses.map((v, i) => ({ ref: { book, chapter: Number(ch), from: i + 1, to: i + 1 }, text: v })).filter(h => words.every(w => h.text.toLowerCase().includes(w)));
  });
}

export type Hit = { ref: Ref; text: string; score: number; translation: string };

const clean = (t: string) => t.toLowerCase().replace(/[^a-z0-9' ]/g, ' ');

export function searchText(query: string, scope: 'all' | 'ot' | 'nt' = 'all'): Hit[] {
  const q = clean(query).trim();
  const words = q.split(/\s+/).filter(w => w.length > 1);
  if (!words.length) return [];
  return Object.entries(known).flatMap(([k, verses]) => {
    const [, tr, name, ch] = k.match(/^(\w+) (.+) (\d+)$/)!;
    const book = books.findIndex(b => b.en === name);
    if (scope !== 'all' && books[book].nt !== (scope === 'nt')) return [];
    return verses.flatMap((line, i) => {
      if (!line) return [];
      const t = clean(line);
      const found = words.filter(w => t.split(' ').some(x => x.startsWith(w))).length;
      if (found < Math.max(1, words.length - 1)) return [];
      const score = found * 10 + (t.includes(q) ? 50 : 0);
      return [{ ref: { book, chapter: Number(ch), from: i + 1, to: i + 1 }, text: line, score, translation: tr }];
    });
  }).sort((a, b) => b.score - a.score);
}
