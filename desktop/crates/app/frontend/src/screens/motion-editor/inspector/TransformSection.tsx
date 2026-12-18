import { Section } from './Fields';
import { PropRow } from './PropRow';
import type { LayerCtx } from './props';
import { t } from '../../../i18n';

export function TransformSection({ ctx }: { ctx: LayerCtx }) {
  const ensure = () => {
    if (ctx.layer.transform) return;
    ctx.onLayer({ ...ctx.layer, transform: { anchor: [0, 0], position: [0, 0], scale: [1, 1], rotation: 0, opacity: 1, skew: 0 } });
  };
  if (!ctx.layer.transform) return <Section title={t("Transform")}><button onClick={ensure}>{t("Add transform")}</button></Section>;
  return (
    <Section title={t("Transform")}>
      <PropRow ctx={ctx} path="transform.anchor" label={t("Anchor")} kind="vec2" />
      <PropRow ctx={ctx} path="transform.position" label={t("Position")} kind="vec2" />
      <PropRow ctx={ctx} path="transform.scale" label={t("Scale")} kind="vec2" step={0.01} />
      <PropRow ctx={ctx} path="transform.rotation" label={t("Rotation")} kind="number" />
      <PropRow ctx={ctx} path="transform.opacity" label={t("Opacity")} kind="number" step={0.01} min={0} max={1} />
      <PropRow ctx={ctx} path="transform.skew" label={t("Skew")} kind="number" />
    </Section>
  );
}
