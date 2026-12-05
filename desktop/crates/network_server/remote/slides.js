'use strict';

const SECTIONS = {
  verse: ['V', '#4f91e8', 'Verse'], pre_chorus: ['PC', '#efa34a', 'Pre-chorus'], chorus: ['C', '#e76774', 'Chorus'], bridge: ['BR', '#aa84df', 'Bridge'],
  intro: ['I', '#50c6d6', 'Intro'], outro: ['O', '#ddbd53', 'Outro'], tag: ['T', '#79c56b', 'Tag'], other: ['', '#a3a8b2', 'Part'],
};
const KINDS = { text: 'Text', image: 'Image', video: 'Video', audio: 'Audio', presentation: 'Slides', capture: 'Screen' };

function splitSlides(lyrics) {
  const slides = [];
  let current = [];
  for (const line of lyrics.replace(/\r\n?/g, '\n').split('\n')) {
    if (!line.trim()) { if (current.length) { slides.push(current.join('\n')); current = []; } }
    else current.push(line.trim());
  }
  if (current.length) slides.push(current.join('\n'));
  return slides;
}

function sectionInfo(section) {
  const [prefix, color, label] = SECTIONS[section.kind] || SECTIONS.other;
  const code = (section.kind === 'other' ? (section.name || '').trim().charAt(0).toUpperCase() || 'P' : prefix) + (section.number ?? '');
  const name = section.kind === 'other' ? (section.name || label) : `${label}${section.number != null ? ` ${section.number}` : ''}`;
  return { code, color: section.color || color, name };
}

function slidesOf(item) {
  const kind = item?.kind;
  if (!kind) return [];
  if (kind.kind === 'text') {
    if (item.song?.sections?.length) {
      return item.song.sections.flatMap(section => {
        const info = sectionInfo(section);
        return splitSlides(section.lyrics).map(text => ({ text, ...info }));
      });
    }
    const captions = kind.data.captions ?? [];
    if (captions.length) return kind.data.steps.map((text, i) => ({ text, code: captions[i]?.match(/(\d+(?::\d+)?) \(/)?.[1] ?? String(i + 1), color: '#c9a24a', name: captions[i] ?? '' }));
    return kind.data.steps.map((text, i) => ({ text, code: String(i + 1), color: null, name: '' }));
  }
  if (kind.kind === 'presentation') return (kind.data.slides ?? []).map((_, i) => ({ text: `Slide ${i + 1}`, code: String(i + 1), color: null, name: '' }));
  return [];
}
