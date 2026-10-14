export const initialize: (directory: string, mode: number) => void;
export const frame: (mask: number) => ArrayBuffer;
export const close: () => void;

export const pointer: (phase: number, id: number, x: number, y: number) => void;
