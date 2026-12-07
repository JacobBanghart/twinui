// twinui-photos on iOS: UIImagePickerController with its square editing (expo-image-picker's
// allowsEditing), from the library or the camera; the edited image as a JPEG at quality 0.8.

import UIKit

// Every pick is answered exactly once, however the picker ends: Rust shows one picker at a time,
// and a lost answer would leave every later pick answered Cancelled.
final class TwinPhotos: NSObject, PhotosPlatform, UIImagePickerControllerDelegate, UINavigationControllerDelegate,
    UIAdaptivePresentationControllerDelegate, @unchecked Sendable
{
    private static let shared = TwinPhotos()

    static func install() {
        installPhotosPlatform(platform: shared)
    }

    func pick(source: Source) {
        DispatchQueue.main.async {
            let picker = UIImagePickerController()
            let type: UIImagePickerController.SourceType = source == .camera ? .camera : .photoLibrary
            // No camera (the simulator): the library instead.
            picker.sourceType = UIImagePickerController.isSourceTypeAvailable(type) ? type : .photoLibrary
            picker.allowsEditing = true
            picker.delegate = self
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            guard let top else { return photosPicked(photo: .failed) }
            picker.presentationController?.delegate = self
            // UIKit refuses to present from a controller that's going away or off screen, with only a
            // log line and no delegate call. (presentedViewController isn't set at once for a picker
            // that runs out of process, so it can't tell afterwards.)
            guard !top.isBeingDismissed, top.viewIfLoaded?.window != nil else { return photosPicked(photo: .failed) }
            top.present(picker, animated: true)
        }
    }

    /// Swiped away: UIImagePickerController doesn't call imagePickerControllerDidCancel then.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        photosPicked(photo: .cancelled)
    }

    func imagePickerController(
        _ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]
    ) {
        picker.dismiss(animated: true)
        let image = (info[.editedImage] ?? info[.originalImage]) as? UIImage
        let file = FileManager.default.temporaryDirectory
            .appendingPathComponent("twinui_photo_\(Int(Date().timeIntervalSince1970 * 1000)).jpg")
        guard let data = image?.jpegData(compressionQuality: 0.8), (try? data.write(to: file)) != nil else {
            return photosPicked(photo: .failed)
        }
        photosPicked(photo: .picked(path: file.path))
    }

    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) {
        picker.dismiss(animated: true)
        photosPicked(photo: .cancelled)
    }
}
