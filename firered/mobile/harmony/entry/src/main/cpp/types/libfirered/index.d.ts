export const initialize: (directory: string, mode: number) => void;
export const frame: (mask: number) => ArrayBuffer;
export const close: () => void;
export const touchConfigure: (values: number[]) => void;
export const touchEvent: (kind: number, id: number, x: number, y: number) => number;
export const touchLayout: () => number[];

export const pointer: (phase: number, id: number, x: number, y: number) => void;
