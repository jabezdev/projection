import WebAddressForm from '../../../../columns/rundown/insert/WebAddressForm';
import type { CaptureSource } from '../../../../api/models';
import { WEB_SIZES, sourceNeedsStepControls } from '../../../../library/liveSources';

export function WebFields({ source, onSource }: { source: CaptureSource | null; onSource: (source: CaptureSource) => void }) {
  const web = source?.kind === 'web' ? source : null;
  return <div className="capture-sources web-fields">
    <small>Web page, YouTube, Google Slides or Canva</small>
    <WebAddressForm key={web?.id ?? ''} initial={web?.id ?? ''} submit={web ? 'Use this address' : 'Add'} onAdd={next => onSource({ ...next, mode: web?.mode })}/>
    {web && <label>Page size<select aria-label="Page size" value={web.mode ?? '1280x720'} onChange={e => onSource({ ...web, mode: e.target.value })}>
      {WEB_SIZES.map(size => <option key={size} value={size}>{size.replace('x', ' × ')}{size === '1280x720' ? ' (lighter)' : ' (sharper)'}</option>)}
    </select></label>}
    {web && sourceNeedsStepControls(web) && <small>The deck must be shared with "Anyone with the link", or published to the web. While it is live, Previous and Next in the rundown card change slide.</small>}
    <small>The page loads only while this item is cued, so it needs the internet then. Open it once before the service to be sure. Its sound plays through this computer's default speakers.</small>
  </div>;
}
