export type Source = {
  id: string;
  name: string;
  signal: boolean;
  detail: string;
  fit: string;
  proj: boolean;
  conf: boolean;
};

export const initialSources: Source[] = [
  { id: 'hdmi', name: 'Laptop HDMI', signal: false, detail: 'No signal, HDMI capture card', fit: 'Fit', proj: true, conf: false },
  { id: 'zoom', name: 'Zoom call', signal: true, detail: 'Zoom Meeting window, 1920×1080, 30 fps', fit: 'Fit', proj: true, conf: true },
  { id: 'cam1', name: 'Camera 1', signal: true, detail: 'USB Cam Link, 1920×1080, 60 fps', fit: 'Fill', proj: true, conf: false },
  { id: 'web', name: 'Browser', signal: true, detail: 'Chromium window, 1280×720, 30 fps', fit: 'Fit', proj: true, conf: true },
];
