// Apple's decoder as an independent check of our video files (ADR 0040).
//
//   avfoundation <file> <frame> [<x> <y>]…
//
// Prints the track's codec and color tags as AVFoundation reads them, decodes every frame and
// prints the reader's status and the frame count, and for frame <frame> prints each point's
// color as a color-managed player shows it on an sRGB display: Core Image honors the decoded
// buffer's tags and renders into 8-bit sRGB.

import AVFoundation
import CoreImage

func fail(_ message: String) -> Never {
    print("error \(message)")
    exit(1)
}

let args = CommandLine.arguments
guard args.count >= 3, let wanted = Int(args[2]) else { fail("usage: avfoundation <file> <frame> [<x> <y>]…") }
let points: [(Int, Int)] = stride(from: 3, to: args.count - 1, by: 2).map { (Int(args[$0]) ?? 0, Int(args[$0 + 1]) ?? 0) }

let asset = AVURLAsset(url: URL(fileURLWithPath: args[1]))
let done = DispatchSemaphore(value: 0)
Task {
    defer { done.signal() }
    guard let track = try? await asset.loadTracks(withMediaType: .video).first else { fail("no video track") }
    guard let desc = try? await track.load(.formatDescriptions).first else { fail("no format description") }
    let sub = CMFormatDescriptionGetMediaSubType(desc)
    print("codec", String(bytes: [24, 16, 8, 0].map { UInt8(sub >> $0 & 0xff) }, encoding: .ascii) ?? "?")
    let ext = CMFormatDescriptionGetExtensions(desc) as? [String: Any] ?? [:]
    for (name, key) in [
        ("primaries", kCMFormatDescriptionExtension_ColorPrimaries),
        ("transfer", kCMFormatDescriptionExtension_TransferFunction),
        ("matrix", kCMFormatDescriptionExtension_YCbCrMatrix),
        ("full_range", kCMFormatDescriptionExtension_FullRangeVideo),
    ] {
        print(name, ext[key as String].map { "\($0)" } ?? "-")
    }

    // Decode to the codec's own sample layout, so no conversion stands between the decoder and
    // Core Image but the one the tags ask for.
    let format = sub == kCMVideoCodecType_H264
        ? kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        : kCVPixelFormatType_422YpCbCr10BiPlanarVideoRange
    guard let reader = try? AVAssetReader(asset: asset) else { fail("no reader") }
    let output = AVAssetReaderTrackOutput(track: track, outputSettings: [kCVPixelBufferPixelFormatTypeKey as String: format])
    reader.add(output)
    reader.startReading()
    let srgb = CGColorSpace(name: CGColorSpace.sRGB)!
    let context = CIContext(options: [.workingColorSpace: CGColorSpace(name: CGColorSpace.extendedLinearSRGB)!])
    var frames = 0
    while let sample = output.copyNextSampleBuffer() {
        guard let buffer = CMSampleBufferGetImageBuffer(sample) else { continue }
        if frames == wanted {
            let image = CIImage(cvPixelBuffer: buffer)
            let (w, h) = (Int(image.extent.width), Int(image.extent.height))
            var rgba = [UInt8](repeating: 0, count: w * h * 4)
            context.render(image, toBitmap: &rgba, rowBytes: w * 4, bounds: image.extent, format: .RGBA8, colorSpace: srgb)
            for (x, y) in points where x < w && y < h {
                let i = (y * w + x) * 4
                print("pixel", x, y, String(format: "%02x%02x%02x", rgba[i], rgba[i + 1], rgba[i + 2]))
            }
        }
        frames += 1
    }
    print("status", reader.status == .completed ? "completed" : "failed \(reader.error.map { "\($0)" } ?? "")")
    print("frames", frames)
}
done.wait()
