// Guest-only panel. The Python owner runs every probe and holds the sequence
// lock. The only output from here is a receipt for a displayed offer.
import Foundation

/// Require a distinct press after the label was drawn. A second click in
/// a double-click can arrive after a fast probe has already returned.
/// A delayed mouse-up from a busy or superseded offer must do nothing.
struct Click {
    /// Only a complete click on the current offer can prove a rejection.
    /// A stale mouse-up tells us nothing about the command on screen.
    enum Outcome { case ignore, filtered, send }
    private var armedAt = Double.infinity
    private var down = Outcome.ignore
    private var distinctAfter = 0.0

    mutating func arm(at time: Double) {
        armedAt = time
        down = .ignore
    }

    mutating func press(at time: Double, count: Int, interval: Double, plain: Bool = true) {
        // Even two events delivered as separate single clicks mustn't
        // advance two frames at double-click speed.
        if !(time > armedAt) {
            down = .ignore
        } else {
            down = plain && count == 1 && time > distinctAfter ? .send : .filtered
        }
        distinctAfter = max(distinctAfter, time + interval)
    }

    mutating func release(inside: Bool) -> Outcome {
        defer { down = .ignore }
        return inside ? down : .ignore
    }
}

/// The first request came from Terminal. All other offers wait on the operator.
struct Offer: Decodable {
    let task, status, label, token: String
    let starting: Bool

    /// A disabled button can still carry the Finder instruction. Only
    /// ordinary completion and stop responses leave the label blank.
    var caption: String {
        if !label.isEmpty { return label }
        return status.hasPrefix("Complete") ? "Complete" : "Stopped"
    }
}

#if CHECK_INPUT
// No application or window is created by this test.
let finder = Offer(task: "test", status: "Check Finder", label: "Double-click an unselected folder icon",
                   token: "", starting: false)
precondition(finder.caption == finder.label)
precondition(Offer(task: "test", status: "STOP", label: "", token: "", starting: false).caption == "Stopped")
precondition(Offer(task: "test", status: "Complete", label: "", token: "", starting: false).caption == "Complete")
var click = Click()
click.press(at: 1, count: 1, interval: 0.5)
click.arm(at: 2)
precondition(click.release(inside: true) == .ignore) // busy at mouse-down
click.press(at: 1.5, count: 1, interval: 0.5)
precondition(click.release(inside: true) == .ignore) // queued before the new label
click.press(at: 3, count: 1, interval: 0.5)
precondition(click.release(inside: true) == .send)
precondition(click.release(inside: true) == .ignore)
click.arm(at: 3.1)
click.press(at: 3.2, count: 1, interval: 0.5)
precondition(click.release(inside: true) == .filtered) // single click too soon on the next step
click.press(at: 3.8, count: 2, interval: 0.5)
precondition(click.release(inside: true) == .filtered) // OS-reported double click
click.press(at: 4.4, count: 1, interval: 0.5)
precondition(click.release(inside: true) == .send) // distinct click on the still-pending offer
click.press(at: 4.5, count: 1, interval: 0.5)
click.arm(at: 5)
precondition(click.release(inside: true) == .ignore) // stale filtered press
click.press(at: 5.1, count: 1, interval: 0.5, plain: false)
precondition(click.release(inside: true) == .filtered) // modified click
click.press(at: 6, count: 1, interval: 0.5)
precondition(click.release(inside: false) == .ignore)
click.press(at: 7, count: 1, interval: 0.5)
click.arm(at: 7.1)
precondition(click.release(inside: true) == .ignore) // valid press, but on the previous offer
#else
import AppKit

/// Only handle mouse clicks inside our own buttons. In particular, Return
/// while typing in Farhelm must never activate the pending operation.
final class Button: NSButton {
    var click = Click()
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override var acceptsFirstResponder: Bool { false }
    override var needsPanelToBecomeKey: Bool { false }

    override func mouseDown(with event: NSEvent) {
        let plain = event.modifierFlags.intersection([.command, .option, .control, .shift]).isEmpty
        click.press(at: event.timestamp, count: event.clickCount,
                    interval: NSEvent.doubleClickInterval, plain: isEnabled && plain)
    }

    override func mouseUp(with event: NSEvent) {
        let point = convert(event.locationInWindow, from: nil)
        let outcome = click.release(inside: bounds.contains(point))
        guard isEnabled, let panel = window as? Panel else { return }
        switch outcome {
        case .send:
            panel.pressed(self)
        case .filtered:
            panel.filtered(self)
        case .ignore:
            break
        }
    }
}

/// Float above the guest windows even across Quit. Leave the title bars
/// accessible at either zoom level. Move only the panel if it covers a field.
final class Panel: NSPanel {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }

    let binding = NSTextField(labelWithString: "")
    let result = NSTextField(labelWithString: "")
    let run = Button()
    let terminal = Button()
    let move = Button()
    var pending: Offer?

    init() {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 310, height: 108),
                   styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        level = .floating
        hidesOnDeactivate = false
        isFloatingPanel = true
        for (item, frame) in [
            (binding, NSRect(x: 10, y: 80, width: 290, height: 20)),
            (result, NSRect(x: 10, y: 58, width: 290, height: 20)),
            (run, NSRect(x: 6, y: 30, width: 298, height: 28)),
            (terminal, NSRect(x: 6, y: 3, width: 152, height: 26)),
            (move, NSRect(x: 158, y: 3, width: 146, height: 26))
        ] as [(NSView, NSRect)] {
            item.frame = frame
            contentView!.addSubview(item)
        }
        for button in [run, terminal, move] {
            button.bezelStyle = .rounded
        }
        terminal.title = "Use Terminal"
        move.title = "Move panel"
        move.click.arm(at: ProcessInfo.processInfo.systemUptime)
        changeCorner()
    }

    /// Stay within the visible screen even when the Dock is at the side.
    func changeCorner() {
        guard let area = NSScreen.main?.visibleFrame else { exit(1) }
        let x = frame.midX < area.midX ? area.maxX - frame.width - 6 : area.minX + 6
        setFrameOrigin(NSPoint(x: x, y: area.minY + 6))
    }

    /// The previous result stays visible alongside the next operation.
    /// An empty token leaves only a final status until collection.
    func show(_ offer: Offer) {
        binding.stringValue = offer.task
        result.stringValue = offer.status
        pending = offer.token.isEmpty ? nil : offer
        run.title = offer.caption
        run.isEnabled = pending != nil
        terminal.isEnabled = pending != nil
        orderFrontRegardless()
        if offer.starting {
            submit(offer, terminalMode: false)
        } else {
            display()
            let now = ProcessInfo.processInfo.systemUptime
            run.click.arm(at: now)
            terminal.click.arm(at: now)
        }
    }

    /// Keep the previous receipt visible. Only the pending command button
    /// gets this indication. Both submit and show replace its title, so the
    /// indication cannot survive a dispatch or cross an offer boundary.
    func filtered(_ button: Button) {
        guard button === run, let offer = pending else { return }
        run.title = "Not sent · " + offer.label
        display()
    }

    /// Dispatch directly from the checked mouse-up. Native button actions
    /// (including programmatic activation) are never an input route.
    func pressed(_ button: Button) {
        if button === move {
            changeCorner()
        } else if let offer = pending {
            submit(offer, terminalMode: button === terminal)
        }
    }

    /// Disarm both routes before sending anything, including the startup ack.
    func submit(_ offer: Offer, terminalMode: Bool) {
        pending = nil
        run.isEnabled = false
        terminal.isEnabled = false
        run.title = terminalMode ? "Switching to Terminal" : "Busy · " + offer.label
        display()
        let prefix = terminalMode ? "terminal:" : ""
        FileHandle.standardOutput.write(Data((prefix + offer.token + "\n").utf8))
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let panel = Panel()
DispatchQueue.global().async {
    while let line = readLine() {
        guard let offer = try? JSONDecoder().decode(Offer.self, from: Data(line.utf8)) else { exit(1) }
        DispatchQueue.main.async { panel.show(offer) }
    }
    exit(0)
}
app.run()
#endif
