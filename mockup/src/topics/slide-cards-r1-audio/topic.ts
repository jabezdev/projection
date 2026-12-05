import type { TopicMeta } from '../../gallery/registry';

export default {
  title: 'Media cards: audio',
  question: 'How an audio item shows in the stream. Audio plays on the music layer: it never becomes the on-air slide and keeps playing under the next slides until stopped, faded or cleared (F4). The right-column Audio mixer stays. v0 is today. Each card is drawn stopped, then playing.',
  size: [720, 700],
  order: 7,
} satisfies TopicMeta;
