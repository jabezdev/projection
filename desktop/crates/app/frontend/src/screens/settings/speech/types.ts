import type { SpeechSettings } from '../../../api/speech';

export type SectionProps = { settings: SpeechSettings; change: (patch: Partial<SpeechSettings>) => Promise<void> };
