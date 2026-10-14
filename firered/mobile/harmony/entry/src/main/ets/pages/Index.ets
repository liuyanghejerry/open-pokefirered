import { image } from '@kit.ImageKit';
import { common } from '@kit.AbilityKit';
import native from 'libfirered.so';

@Entry
@Component
struct Index {
  private picture: image.PixelMap | undefined = undefined;
  @State status: string = 'FireRed Native';
  @StorageLink('gameActive') @Watch('activeChanged') active: boolean = true;
  private context: CanvasRenderingContext2D = new CanvasRenderingContext2D(new RenderingContextSettings(false));
  private canvasReady: boolean = false;
  private timer: number = -1;
  private heldMask: number = 0;
  private taps: number = 0;
  private running: boolean = false;
  private frames: number = 0;
  private since: number = 0;

  aboutToAppear(): void { this.startGame(0); }
  aboutToDisappear(): void {
    this.stopTimer(); native.close(); this.running = false;
    this.picture?.release(); this.picture = undefined;
  }
  activeChanged(): void {
    if (this.running) native.pointer(3, 0, 0, 0);
    this.heldMask = 0; this.taps = 0;
    if (this.active && this.running) this.startTimer(); else this.stopTimer();
  }
  stopTimer(): void {
    if (this.timer >= 0) clearInterval(this.timer);
    this.timer = -1;
  }
  startTimer(): void {
    this.stopTimer(); this.since = Date.now(); this.frames = 0;
    this.timer = setInterval(() => this.tick(), 17);
  }
  startGame(mode: number): void {
    this.stopTimer(); this.heldMask = 0; this.taps = 0; this.running = false;
    try {
      const ctx = this.getUIContext().getHostContext() as common.UIAbilityContext;
      native.initialize(ctx.filesDir, mode);
      this.picture?.release();
      this.picture = image.createPixelMapSync(new ArrayBuffer(240 * 160 * 4), {
        editable: true, pixelFormat: image.PixelMapFormat.RGBA_8888,
        alphaType: image.AlphaType.OPAQUE, size: { width: 240, height: 160 }
      });
      this.running = true; if (this.active) this.startTimer();
    } catch { this.status = 'Unable to initialize game'; }
  }
  tick(): void {
    if (!this.active || !this.running) return;
    try {
      const data = native.frame(this.heldMask | this.taps); this.taps = 0;
      this.picture?.writeBufferToPixelsSync(data);
      if (this.canvasReady && this.picture) {
        const w = this.context.width; const h = this.context.height;
        const scale = Math.min(w / 240, h / 160);
        this.context.fillStyle = '#000000'; this.context.fillRect(0, 0, w, h);
        this.context.imageSmoothingEnabled = false;
        this.context.drawImage(this.picture, (w - 240 * scale) / 2, (h - 160 * scale) / 2, 240 * scale, 160 * scale);
      }
      this.frames++;
      const now = Date.now();
      if (now - this.since >= 1000) {
        this.status = `FireRed Native · ${Math.round(this.frames * 1000 / (now - this.since))} FPS`;
        this.frames = 0; this.since = now;
      }
    } catch { this.stopTimer(); this.running = false; this.status = 'Game engine stopped'; }
  }
  @Builder
  padButton(label: string, bit: number, size: number = 48) {
    Button(label, { type: ButtonType.Normal }).width(size).height(48)
      .borderRadius(12).fontSize(size > 48 ? 14 : 20).fontWeight(FontWeight.Bold)
      .backgroundColor(bit === 1 || bit === 2 ? '#315DEB' : '#343D50')
      .onTouch((event: TouchEvent) => {
      if (event.type === TouchType.Down) { this.heldMask |= bit; this.taps |= bit; }
      if (event.type === TouchType.Up || event.type === TouchType.Cancel) this.heldMask &= ~bit;
    })
  }
  build() {
    Column({ space: 8 }) {
      Text(this.status).fontColor(Color.White)
      Row({ space: 8 }) {
        Button('FireRed').onClick(() => this.startGame(0)).layoutWeight(1)
        Button('Johto').onClick(() => this.startGame(1)).layoutWeight(1)
      }
      Canvas(this.context).width('100%').layoutWeight(1).onReady(() => { this.canvasReady = true; })
        .onAreaChange(() => { if (this.running) native.pointer(3, 0, 0, 0); })
        .onTouch((event: TouchEvent) => {
          if (!this.running || !this.canvasReady) return;
          if (event.type === TouchType.Cancel) { native.pointer(3, 0, 0, 0); return; }
          const w = this.context.width; const h = this.context.height;
          const scale = Math.min(w / 240, h / 160);
          if (scale <= 0) return;
          const phase = event.type === TouchType.Down ? 0 : event.type === TouchType.Up ? 2 : 1;
          event.changedTouches.forEach((touch: TouchObject) => {
            native.pointer(phase, touch.id, (touch.x - (w - 240 * scale) / 2) / scale, (touch.y - (h - 160 * scale) / 2) / scale);
          });
        })
      Row() {
        Column({ space: 4 }) {
          this.padButton('↑', 64)
          Row({ space: 4 }) {
            this.padButton('←', 32)
            Text('●').width(48).height(48).textAlign(TextAlign.Center).fontColor('#647086')
            this.padButton('→', 16)
          }
          this.padButton('↓', 128)
        }
        Blank()
        Row({ space: 10 }) {
          Column() { Blank().height(32); this.padButton('B', 2) }
          Column() { this.padButton('A', 1); Blank().height(32) }
        }
      }.width('100%').padding({ top: 8, bottom: 8 })
      Row({ space: 16 }) { this.padButton('SELECT', 4, 96); this.padButton('START', 8, 96) }
    }.width('100%').height('100%').padding(16).backgroundColor('#141820')
  }
}
