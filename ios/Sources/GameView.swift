import MetalKit

/// Upload the 480×270 scene to a reusable texture and let Metal scale it.
final class GameView: MTKView {
    let run = Run()
    let timer = UILabel()
    private var displayedTicks: UInt32 = 0
    private let queue: MTLCommandQueue
    private let pipeline: MTLRenderPipelineState
    private let scene: MTLTexture
    private let available = DispatchSemaphore(value: 1)

    init() {
        let gpu = MTLCreateSystemDefaultDevice()!
        queue = gpu.makeCommandQueue()!
        let library = gpu.makeDefaultLibrary()!
        let spec = MTLRenderPipelineDescriptor()
        spec.vertexFunction = library.makeFunction(name: "bellwakeVertex")
        spec.fragmentFunction = library.makeFunction(name: "sampleScene")
        spec.colorAttachments[0].pixelFormat = .bgra8Unorm
        pipeline = try! gpu.makeRenderPipelineState(descriptor: spec)

        let texture = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba8Unorm, width: Int(BELLWAKE_WIDTH),
            height: Int(BELLWAKE_HEIGHT), mipmapped: false)
        texture.storageMode = .shared
        texture.usage = .shaderRead
        scene = gpu.makeTexture(descriptor: texture)!
        super.init(frame: .zero, device: gpu)
        colorPixelFormat = .bgra8Unorm
        isPaused = true
        preferredFramesPerSecond = 60
        timer.text = run.time
    }

    required init(coder: NSCoder) { fatalError("Use GameView()") }

    override func draw(_ rect: CGRect) {
        guard !isPaused else { return }
        run.step(at: DispatchTime.now().uptimeNanoseconds / 1000)
        if displayedTicks != run.ticks {
            displayedTicks = run.ticks
            timer.text = run.time
        }

        // Never stall input or overwrite pixels the GPU is still sampling.
        guard available.wait(timeout: .now()) == .success else { return }
        guard let command = queue.makeCommandBuffer(),
              let pass = currentRenderPassDescriptor, let target = currentDrawable,
              let encoder = command.makeRenderCommandEncoder(descriptor: pass) else {
            available.signal()
            return
        }
        scene.replace(region: MTLRegionMake2D(0, 0, scene.width, scene.height),
                      mipmapLevel: 0, withBytes: run.pixels, bytesPerRow: scene.width * 4)
        encoder.setRenderPipelineState(pipeline)
        encoder.setFragmentTexture(scene, index: 0)
        encoder.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4)
        encoder.endEncoding()
        command.present(target)
        command.addCompletedHandler { [available] _ in available.signal() }
        command.commit()
    }
}
