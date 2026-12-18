import assert from 'node:assert/strict';
import test from 'node:test';
import { chooseOfficeDocument, chooseSlideshow, getSlideshowState, importDocumentText, importGoogleSlides, stepSlideshow } from './presentations.ts';

test('the sandbox explains that importing office files needs the desktop app', async () => {
  for (const attempt of [chooseOfficeDocument(), importDocumentText(), importGoogleSlides('https://docs.google.com/presentation/d/abc'), chooseSlideshow()]) {
    await assert.rejects(attempt, /needs the desktop app/);
  }
});

test('stepping and reading a slide show do nothing without the desktop app', async () => {
  await stepSlideshow('deck.pptx', 'next');
  assert.equal(await getSlideshowState('deck.pptx'), null);
});
