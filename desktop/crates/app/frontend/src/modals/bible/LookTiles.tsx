import type { MediaFile } from '../../api/models';
import { backgroundPath } from '../../api/resolve';
import { Background, SlidePreview } from '../../song/SlidePreview';
import { backgroundChoices, backgroundName } from '../../output/preview';
import { bibleLook, scriptureConfig } from '../../output/looks';
import type { OutputConfig } from '../../output/outputState';
import Popover from '../../ui/Popover';
import { t } from '../../i18n';

type Props = {
  config: OutputConfig; sample: string; media: MediaFile[];
  look?: string; onLook: (look: string | undefined) => void; onEditLooks: () => void;
  background?: string; onBackground: (background: string | undefined) => void;
};

export default function LookTiles({ config, sample, media, look, onLook, onEditLooks, background, onBackground }: Props) {
  const path = background ? backgroundPath(background, media) : '';
  const lookName = bibleLook(config, look)?.name ?? t("Default look");
  const looks = [{ id: undefined, name: t("Default look") }, ...(config.bibleLooks ?? [])];
  return <div className="bible-tiles">
    <Popover label={t("Look: {lookName}", { lookName })} title={t("Choose how the verses look")} className="bible-tile" panelClass="bible-tile-popover" align="right"
      trigger={<><SlidePreview text={sample} background={path} config={scriptureConfig(config, look)}/><span>{t("Look")}<small>{lookName}</small></span></>}>
      {close => <>
        <header>{t("Look for this passage")}</header>
        <div className="bible-tile-grid">{looks.map(l => <button key={l.id ?? 'settings'} type="button" aria-pressed={l.id === look} onClick={() => { close(); onLook(l.id); }}>
          <SlidePreview text={sample} background={path} config={scriptureConfig(config, l.id)}/><span>{l.name}</span>
        </button>)}</div>
        <button type="button" className="bible-tile-more" onClick={() => { close(); onEditLooks(); }}>{t("Edit looks…")}</button>
      </>}
    </Popover>
    <Popover label={t("Background: {name}", { name: backgroundName(background ?? '', media).name })} title={t("Choose the background")} className="bible-tile" panelClass="bible-tile-popover" align="right"
      trigger={<><span className="thumb">{path ? <Background path={path} fit="cover" small/> : <span className="thumb-tile">{t("None")}</span>}</span><span>{t("Background")}<small>{backgroundName(background ?? '', media).name}</small></span></>}>
      {close => <>
        <header>{t("Background for this passage")}</header>
        {backgroundChoices(media).map(group => <section key={group.group}><h3>{group.group}</h3><div className="bible-tile-grid">
          {group.items.map(choice => <button key={choice.value || 'none'} type="button" aria-pressed={choice.value === (background ?? '')} onClick={() => { close(); onBackground(choice.value || undefined); }}>
            <span className="thumb">{choice.path ? <Background path={choice.path} fit="cover" small/> : <span className="thumb-tile">{t("None")}</span>}</span><span>{choice.name}</span>
          </button>)}
        </div></section>)}
      </>}
    </Popover>
  </div>;
}
