import { invoke } from '../../api/tauri';
import type { SpeechStatus } from '../../api/speech';
import type { Toast } from './Toasts';

const confidence = (value: number, complete: boolean) => complete ? (value >= 0.9 ? 'Clearly heard.' : 'Heard, check it.') : 'Only the chapter was heard.';

export function useSpeechToasts(speech: SpeechStatus | null, onSettings: (tab: string) => void, onBible: (reference: string) => void): Toast[] {
  if (!speech) return [];
  const stop = () => void invoke('stop_listening');
  const toasts: Toast[] = [];
  if (speech.error && !speech.listening && !speech.starting) {
    toasts.push({ id: 'speech-error', tone: 'error', title: 'Listening is off', detail: speech.error, action: ['Settings', () => onSettings('speech')], dismiss: () => void invoke('clear_speech_error') });
  } else if (speech.error) {
    toasts.push({ id: 'speech-trouble', tone: 'error', title: 'The recogniser is not answering', detail: speech.error, action: ['Stop', stop], dismiss: stop });
  }
  if (speech.starting || speech.listening) {
    toasts.push({ id: 'speech-on', tone: 'notice', title: speech.starting ? 'Starting to listen…' : 'Listening', detail: speech.starting ? 'Loading the speech recogniser. This can take a few seconds.' : speech.heard ? `Heard: “${speech.heard}”` : 'Waiting for someone to speak.', action: ['Stop', stop], dismiss: stop });
  }
  for (const suggestion of speech.suggestions) {
    toasts.push({ id: `verse-${suggestion.id}`, tone: 'notice', title: `Heard ${suggestion.reference}`, detail: `${confidence(suggestion.confidence, suggestion.complete)} Open it to show it.`,
      action: ['Open', () => { onBible(suggestion.reference); void invoke('dismiss_suggestion', { id: suggestion.id }); }], dismiss: () => void invoke('dismiss_suggestion', { id: suggestion.id }) });
  }
  return toasts;
}
