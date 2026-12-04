export type EditorSelection = { layerId: string | null; propPath: string | null; keyframeIndex: number | null };

export const noSelection: EditorSelection = { layerId: null, propPath: null, keyframeIndex: null };
