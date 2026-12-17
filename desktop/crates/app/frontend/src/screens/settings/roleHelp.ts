import type { Role } from '../../api/input';

export const roleHelp: Record<Role, string> = {
  operator: 'Operator: everything, the same as the keyboard here.',
  presenter: 'Presenter: move through the service and play or pause media. Cannot blank, clear, freeze or send messages.',
  viewer: 'Viewer: only watch what is on screen. Cannot change anything.',
};
