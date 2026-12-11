import UIKit
import DotzukiTouch

/// UIKit owns touch/lifecycle; the shared Rust worker owns the game and save I/O.
final class GameViewController: UIViewController {
    private let screen = UIImageView()
    private let controls = DTZTouchOverlay()
    private let status = UILabel()
    private var engine: UnsafeMutableRawPointer?
    private var pixels = [UInt8](repeating: 0, count: 240 * 160 * 4)
    private var displayLink: CADisplayLink?
    private var controlsSettingsVisible = false
    private var visible = false
    private var active = false
    private var touchBits: UInt8 = 0

    override var prefersStatusBarHidden: Bool { true }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask {
        UIDevice.current.userInterfaceIdiom == .pad ? .all : .allButUpsideDown
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        screen.contentMode = .scaleAspectFit
        screen.layer.magnificationFilter = .nearest
        screen.layer.minificationFilter = .nearest
        for child in [screen, controls] {
            child.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(child)
            NSLayoutConstraint.activate([
                child.leadingAnchor.constraint(equalTo: view.leadingAnchor),
                child.trailingAnchor.constraint(equalTo: view.trailingAnchor),
                child.topAnchor.constraint(equalTo: view.topAnchor),
                child.bottomAnchor.constraint(equalTo: view.bottomAnchor)
            ])
        }
        controls.onInputChanged = { [weak self] bits in self?.touchBits = bits }
        controls.onSettingsVisibilityChanged = { [weak self] shown in
            self?.controlsSettingsVisible = shown
            self?.updatePlayback()
        }
        status.textColor = .white
        status.font = .systemFont(ofSize: 12)
        status.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(status)
        NSLayoutConstraint.activate([
            status.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            status.bottomAnchor.constraint(equalTo: view.safeAreaLayoutGuide.bottomAnchor, constant: -8)
        ])
        NotificationCenter.default.addObserver(self, selector: #selector(becameActive),
            name: UIApplication.didBecomeActiveNotification, object: nil)
        NotificationCenter.default.addObserver(self, selector: #selector(resignedActive),
            name: UIApplication.willResignActiveNotification, object: nil)
        active = UIApplication.shared.applicationState == .active
        startGame()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        visible = true
        displayLink?.invalidate()
        displayLink = CADisplayLink(target: self, selector: #selector(tick))
        displayLink?.preferredFramesPerSecond = 60
        displayLink?.add(to: .main, forMode: .common)
        updatePlayback()
    }
    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        visible = false
        updatePlayback()
        displayLink?.invalidate()
        displayLink = nil
    }
    @objc private func becameActive() { active = true; updatePlayback() }
    @objc private func resignedActive() { active = false; updatePlayback() }

    private func updatePlayback() {
        controls.releaseAll()
        touchBits = 0
        controls.controlsEnabled = active && visible
        let playing = active && visible && !controlsSettingsVisible && engine != nil
        displayLink?.isPaused = !playing
        UIApplication.shared.isIdleTimerDisabled = playing
    }

    private func startGame() {
        controls.releaseAll()
        if let engine = engine { fr_destroy(engine) }
        engine = nil
        do {
            let directory = try FileManager.default.url(for: .applicationSupportDirectory,
                in: .userDomainMask, appropriateFor: nil, create: true)
            engine = directory.path.withCString { fr_create($0, 0) }
            status.text = engine == nil ? "Unable to initialize game" : ""
        } catch {
            status.text = "Unable to open save directory"
        }
        updatePlayback()
    }

    @objc private func tick() {
        guard active, visible, !controlsSettingsVisible, let engine = engine else { return }
        let mask = controls.consumeInput() | touchBits
        let result = pixels.withUnsafeMutableBufferPointer {
            fr_frame(engine, mask, $0.baseAddress, $0.count)
        }
        guard result == 0 else {
            controls.releaseAll()
            fr_destroy(engine)
            self.engine = nil
            status.text = "Game engine stopped"
            updatePlayback()
            return
        }
        let data = Data(pixels) as CFData
        guard let provider = CGDataProvider(data: data),
              let image = CGImage(width: 240, height: 160, bitsPerComponent: 8, bitsPerPixel: 32,
                bytesPerRow: 240 * 4, space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue),
                provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent) else { return }
        screen.image = UIImage(cgImage: image)
    }

    deinit {
        NotificationCenter.default.removeObserver(self)
        displayLink?.invalidate()
        controls.releaseAll()
        if let engine = engine { fr_destroy(engine) }
    }
}
