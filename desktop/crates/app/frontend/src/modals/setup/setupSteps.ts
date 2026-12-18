export type SetupFacts = { monitors: number; projectionAssigned: boolean; shown: boolean; lookChanged: boolean; remoteOn: boolean };
export type SetupTarget = { kind: 'settings'; tab: string } | { kind: 'help'; topic: string };
export type SetupStep = { id: string; title: string; hint: string; auto: boolean; optional: boolean; action?: { label: string; target: SetupTarget } };

export function setupSteps(facts: SetupFacts): SetupStep[] {
  return [
    { id: 'screens', title: 'Connect the projector', optional: false, auto: facts.monitors >= 2 && facts.projectionAssigned,
      hint: facts.monitors >= 2
        ? 'Choose the projector with the screen button next to Projection in the right column. Do the same for Confidence if there is a second small screen.'
        : 'Only one display is connected. Plug in the projector and set Windows to extend the desktop, then choose it with the screen button next to Projection.' },
    { id: 'show', title: 'Check the picture', optional: false, auto: facts.shown,
      hint: 'Press Show on Projection and on Confidence. Walk to the back of the room and read the text. Press Hide when you are done.' },
    { id: 'look', title: 'Choose how lyrics look', optional: false, auto: facts.lookChanged,
      hint: 'Pick the font, size and colours in Projection settings. The preview beside them is what the room sees.',
      action: { label: 'Open Projection settings', target: { kind: 'settings', tab: 'projection' } } },
    { id: 'practice', title: 'Try the sample service', optional: false, auto: false,
      hint: 'Click a lyric line in the middle column to put it on air. Press Page Down for the next line, B for black, and ? any time for help.',
      action: { label: 'Open the first steps in Help', target: { kind: 'help', topic: 'first-service' } } },
    { id: 'remote', title: 'Control it from a phone', optional: true, auto: facts.remoteOn,
      hint: 'Turn on the phone remote, then scan the code on the phone. It only works on the church network.',
      action: { label: 'Open Remote settings', target: { kind: 'settings', tab: 'remote' } } },
  ];
}

export function progress(steps: SetupStep[], manual: ReadonlySet<string>): { done: number; total: number } {
  const required = steps.filter(step => !step.optional);
  return { done: required.filter(step => step.auto || manual.has(step.id)).length, total: required.length };
}
