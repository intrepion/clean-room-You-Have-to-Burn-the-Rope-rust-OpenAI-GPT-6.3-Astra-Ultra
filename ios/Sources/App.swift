import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private let controller = GameController()

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
               options connectionOptions: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.rootViewController = controller
        self.window = window
        window.makeKeyAndVisible()
    }

    func sceneDidBecomeActive(_ scene: UIScene) { controller.screen.isPaused = false }

    func sceneWillResignActive(_ scene: UIScene) {
        controller.screen.isPaused = true
        controller.screen.run.pause()
    }
}

final class GameController: UIViewController {
    let screen = GameView()
    private let header = UIStackView()
    private let controls = UIStackView()
    private let ink = UIColor(red: 0.09, green: 0.09, blue: 0.21, alpha: 1)
    private let gold = UIColor(red: 1, green: 0.80, blue: 0.46, alpha: 1)
    private let cream = UIColor(red: 1, green: 0.95, blue: 0.87, alpha: 1)

    override var prefersStatusBarHidden: Bool { true }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = ink
        view.addSubview(screen)
        for stack in [header, controls] {
            stack.distribution = .fillEqually
            stack.spacing = 8
            view.addSubview(stack)
        }

        let title = UILabel()
        title.text = "BELLWAKE"
        let status = UILabel()
        status.text = "LOCAL"
        for label in [title, screen.timer, status] {
            label.textAlignment = .center
            label.textColor = label === screen.timer ? cream : gold
            label.font = .monospacedSystemFont(ofSize: 15, weight: .bold)
            label.adjustsFontSizeToFitWidth = true
            header.addArrangedSubview(label)
        }

        let restart = UIButton(type: .system)
        restart.setTitle("Restart", for: .normal)
        restart.tintColor = cream
        restart.addTarget(self, action: #selector(restartRun), for: .touchUpInside)
        header.addArrangedSubview(restart)

        controls.addArrangedSubview(control("◀", BELLWAKE_LEFT))
        controls.addArrangedSubview(control("▶", BELLWAKE_RIGHT))
        controls.addArrangedSubview(UIView())
        controls.addArrangedSubview(control("JUMP", BELLWAKE_JUMP))

        let base = ProcessInfo.processInfo.environment["BELLWAKE_SERVER"]
        Task { status.text = await discoveryStatus(base: base) }
    }

    private func control(_ title: String, _ bit: Int32) -> UIButton {
        var style = UIButton.Configuration.filled()
        style.title = title
        style.baseBackgroundColor = bit == BELLWAKE_JUMP ? gold : cream
        style.baseForegroundColor = ink
        let button = UIButton(configuration: style)
        button.tag = Int(bit)
        button.addTarget(self, action: #selector(press(_:)), for: .touchDown)
        button.addTarget(self, action: #selector(release(_:)),
                         for: [.touchUpInside, .touchUpOutside, .touchCancel])
        return button
    }

    @objc private func press(_ button: UIButton) { screen.run.press(UInt8(button.tag)) }
    @objc private func release(_ button: UIButton) { screen.run.release(UInt8(button.tag)) }
    @objc private func restartRun() { screen.run.restart() }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let area = view.safeAreaLayoutGuide.layoutFrame.insetBy(dx: 8, dy: 4)
        header.frame = CGRect(x: area.minX, y: area.minY, width: area.width, height: 44)
        controls.frame = CGRect(x: area.minX, y: area.maxY - 54, width: area.width, height: 54)
        let room = CGRect(x: area.minX, y: header.frame.maxY, width: area.width,
                          height: max(1, controls.frame.minY - header.frame.maxY - 6))
        let width = CGFloat(BELLWAKE_WIDTH)
        let height = CGFloat(BELLWAKE_HEIGHT)
        let scale = min(room.width / width, room.height / height)
        screen.bounds.size = CGSize(width: width * scale, height: height * scale)
        screen.center = CGPoint(x: room.midX, y: room.midY)
    }
}
