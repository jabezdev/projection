import type { MediaFile, ServiceItem, SessionItem } from '../../api/models';
import { Icon, type IconName } from '../../ui/Icons';
import Popover from '../../ui/Popover';
import { Background } from '../../song/SlidePreview';
import { backgroundChoices } from '../../output/preview';
import { t } from '../../i18n';

type Props = { item: SessionItem; source?: ServiceItem; media: MediaFile[]; icon: IconName; onPick: (background: string | undefined) => void };

export default function ItemArt({ item, source, media, icon, onPick }: Props) {
  const title = item.title || 'item';
  const song = source?.content.kind === 'song';
  const value = source?.background;
  const art = item.background ? <span className="thumb"><Background path={item.background} fit="cover" small/><span className="run-art-glyph"><Icon name={icon}/></span></span> : <Icon name={icon}/>;

  return <Popover label={t("Background for {title}", { title })} title={t("Change the background")} className="run-art is-picker" trigger={art} panelClass="run-background-popover">
    {close => <>
      <header>{t("Background for {title}", { title })}</header>
      {song && <button className="run-background-default" aria-pressed={value === undefined} onClick={() => { close(); onPick(undefined); }}>{t("Song’s own background")}</button>}
      {backgroundChoices(media).map(group => <section key={group.group}><h3>{group.group}</h3><div className="run-background-grid">
        {group.items.map(choice => <button key={choice.value || 'none'} aria-pressed={choice.value === (value ?? null)} onClick={() => { close(); onPick(choice.value); }}>
          <span className="thumb">{choice.path ? <Background path={choice.path} fit="cover" small/> : <span className="thumb-tile">{t("None")}</span>}</span>
          <span>{choice.name}</span>
        </button>)}
      </div></section>)}
      <small>{t("Applies to this service only.")}</small>
    </>}
  </Popover>;
}
