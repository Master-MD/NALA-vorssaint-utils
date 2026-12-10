NALA_MUTATIONS_SPEC_V1
349
42
call audio protection is absent by default
5
mixer
58
Sources/Vorssaint/Services/Audio/MixerRoutingSupport.swift
133
        if !allowCallAppVolume, needsScreenSharingProtection(bundleIdentifier: bundleIdentifier) {
            return true
        }

0

73
com.hnc.Discord cannot be tapped by saved gain or routing while protected
49
call audio protection accepts an old engine build
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
34
        builds.invalidate(app.id)

0

84
com.hnc.Discord rejects late reads and builds without cancelling another app's build
40
Vorssaint named as the secure input lead
10
repository
47
Sources/Vorssaint/Core/SecureInputSupport.swift
65
                guard app.pid != ownPid else { return .unknown }

0

75
Vorssaint recorded as the active app is never named as holding secure input
44
the secure input monitor forgets its own pid
10
repository
47
Sources/Vorssaint/Core/SecureInputMonitor.swift
30
            ownPid: getpid(),

24
            ownPid: -1,

77
the secure input monitor passes its own pid, so the row never names Vorssaint
47
the switcher page names the secure input holder
12
localization
41
Sources/Vorssaint/Core/Localization.swift
95
secureInputSwitcherHeldFormat: "%@ was the active app when it turned on and may be holding it. 
50
secureInputSwitcherHeldFormat: "%@ is holding it. 
72
the switcher page offers the recorded app as a lead, never as the holder
41
the switcher page sends people to log out
12
localization
41
Sources/Vorssaint/Core/Localization.swift
251
secureInputSwitcherUnattributed: "The app holding it cannot be named. Until it turns off, macOS hides your keystrokes from the switcher and ⌘Tab opens the macOS switcher instead. Dismiss any open password field, or log out and back in, to clear it."
204
secureInputSwitcherUnattributed: "No running app claims it. Until it turns off, macOS hides your keystrokes from the switcher and ⌘Tab opens the macOS switcher instead. Log out and back in to clear it."
82
localization en-US switcher secure input captions give the typing captions' advice
42
screenshot OCR reuses a request generation
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenTextService.swift
57
        recognitionGeneration += 1
        let generation
22
        let generation
58
only the latest OCR request copies, with newestFirst=false
48
screenshot OCR ignores the line-break preference
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenTextService.swift
73
UserDefaults.standard.bool(forKey: DefaultsKey.screenOCRRemoveLineBreaks)
4
true
52
OCR respects QR=false, joinLines=false, preview=true
48
screenshot OCR ignores the unified QR preference
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenTextService.swift
91
UserDefaults.standard.bool(
                    forKey: DefaultsKey.screenOCRDetectQRCodes)
4
true
53
OCR respects QR=false, joinLines=false, preview=false
39
screenshot OCR button is always visible
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
43
if featureRuntime.isAvailable(.screenOCR) {
9
if true {
34
OCR button is absent when disabled
38
screenshot OCR button is always hidden
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
43
if featureRuntime.isAvailable(.screenOCR) {
10
if false {
49
enabling OCR reveals exactly one localized button
38
screenshot OCR button loses its action
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
24
Button(action: copyText)
18
Button(action: {})
54
pressing the rendered OCR button calls its action once
50
screenshot OCR button stops observing availability
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
66
@ObservedObject private var featureRuntime = FeatureRuntime.shared
50
private let featureRuntime = FeatureRuntime.shared
49
enabling OCR reveals exactly one localized button
45
island screenshot OCR button is always hidden
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
53
if embedded, featureRuntime.isAvailable(.screenOCR) {
10
if false {
64
embedded=true: enabling OCR reveals exactly one localized button
57
floating screenshot OCR button widens the full action row
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
53
if embedded, featureRuntime.isAvailable(.screenOCR) {
43
if featureRuntime.isAvailable(.screenOCR) {
69
embedded=false: only the island toolbar makes room for the OCR button
54
screenshot OCR hands Vision an oversized capture whole
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenTextService.swift
73
ScreenTextService.outcome(for: ScreenTextService.recognitionImage(image),
37
ScreenTextService.outcome(for: image,
78
an oversized capture is scaled to the recognition bound before Vision reads it
46
preview Copy text races the after-capture copy
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
118
        ScreenshotService.shared.afterAutoCopy {
            ScreenTextService.shared.copyText(from: image)
        }

55
        ScreenTextService.shared.copyText(from: image)

67
Copy text closes at once and waits for a pending after-capture copy
50
Copy text stops waiting for the after-capture copy
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotService.swift
32
            await pending.value

0

68
Copy text waits while the after-capture copy is still being prepared
35
compact rail eagerly builds history
5
notch
48
Sources/Vorssaint/UI/Notch/NotchComponents.swift
67
                    LazyHStack(alignment: .top, spacing: spacing) {
63
                    HStack(alignment: .top, spacing: spacing) {
68
a thousand history entries create only the visible rail neighborhood
52
home page tiles scroll instead of closing their gaps
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
49
    static let shortcutLeastSpacing: CGFloat = 0

49
    static let shortcutLeastSpacing: CGFloat = 8

62
the home page's tiles never scroll while they fit side by side
26
rail ignores its least gap
5
notch
48
Sources/Vorssaint/UI/Notch/NotchComponents.swift
30
least: leastSpacing ?? spacing
14
least: spacing
76
a rail that closes its gaps keeps four tiles whole across the narrowest page
40
home page rows scroll instead of closing
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
52
    static let shortcutLeastRowSpacing: CGFloat = 6

52
    static let shortcutLeastRowSpacing: CGFloat = 8

76
a home page rail that would scroll takes the row it is a few points short of
38
home page rows close past their titles
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
52
    static let shortcutLeastRowSpacing: CGFloat = 6

52
    static let shortcutLeastRowSpacing: CGFloat = 0

35
rows close no further than 6 points
38
fitting home page rail closes its rows
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
76
spacing: shortcutSpacing, least: shortcutLeastSpacing, width: width) == nil,
84
spacing: shortcutSpacing, least: shortcutLeastSpacing, width: width) == nil || true,
54
any other home page rail keeps its rows and their gaps
43
a custom width stops at a fitted page's own
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
65
let preferred = layout == .custom ? chosen : pageContentWidth.map
36
let preferred = pageContentWidth.map
78
a width set by hand is the island's on the player, the timer and the home page
44
a preset's fitted pages take its whole width
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
44
let preferred = layout == .custom ? chosen :
45
let preferred = layout != .compact ? chosen :
36
the player is no wider than it needs
34
island rail keeps the full row gap
5
notch
50
Sources/Vorssaint/UI/Notch/NotchControlsView.swift
37
rowSpacing: layout.shortcutRowSpacing
39
rowSpacing: NotchLayout.shortcutSpacing
55
the home page's rail spaces its rows as its layout does
53
Tools page tiles scroll instead of closing their gaps
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
45
    static let toolLeastSpacing: CGFloat = 0

45
    static let toolLeastSpacing: CGFloat = 6

63
the Tools page's tiles never scroll while they fit side by side
60
Tools arrows walk the columns of a rail that closed its gaps
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
64
least: NotchLayout.toolLeastSpacing, width: contentWidth) != nil
59
least: NotchLayout.toolSpacing, width: contentWidth) != nil
59
the Tools arrows walk rows exactly when the rail draws rows
42
closed Tools rail runs its titles together
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
46
max(0, toolSpacing - (gap ?? toolSpacing)) / 2
46
max(0, toolSpacing - (gap ?? toolSpacing)) * 0
87
titles in a Tools rail that closed its gaps stay as far apart as its spacing keeps them
39
preview recreates the scratchpad editor
5
notch
52
Sources/Vorssaint/UI/Notch/NotchScratchpadView.swift
58
                        .opacity(pad.isPreviewing ? 0 : 1)
104
                        .id(pad.isPreviewing)
                        .opacity(pad.isPreviewing ? 0 : 1)
50
preview preserves the same editor and undo history
46
floating scratchpad takes another host's focus
5
notch
61
Sources/Vorssaint/Services/QuickTools/ScratchpadService.swift
89
guard let panel, panel.isVisible, !requiresKeyWindow || panel.isKeyWindow else { return }
48
guard let panel, panel.isVisible else { return }
79
document actions preserve island focus with the floating host visible or hidden
55
scratchpad toggle trusts only the hand-cleared key flag
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
59
let panel, panel.isKeyWindow || NSApp.keyWindow === panel {
30
let panel, panel.isKeyWindow {
78
the shortcut closes a reopened Scratchpad AppKit still keeps as its key window
58
scratchpad toggle takes a missing panel for the key window
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
59
let panel, panel.isKeyWindow || NSApp.keyWindow === panel {
57
panel?.isKeyWindow == true || NSApp.keyWindow === panel {
59
an island without a panel is never taken for the key window
59
closing the island keeps the keyboard AppKit still gives it
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
47
        else { return }
        next.makeKey()

41
        else { return }
        _ = next

83
closing the island hands the keyboard back to Settings while Vorssaint stays active
59
closing the island takes the keyboard from the app in front
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
119
              NSWorkspace.shared.frontmostApplication?.processIdentifier == ProcessInfo.processInfo.processIdentifier,

0

73
closing the island leaves the keyboard alone while another app takes over
51
closing the island hands the keyboard to any window
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
70
$0 !== panel && $0.isVisible && $0.isOnActiveSpace && $0.canBecomeMain
12
$0 !== panel
70
closing the island hands the keyboard only to a visible regular window
60
closing the island hands the keyboard to the backmost window
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
46
let next = NSApp.orderedWindows.first(where: {
45
let next = NSApp.orderedWindows.last(where: {
83
closing the island hands the keyboard to the frontmost regular window on this Space
54
closing the island hands the keyboard to another Space
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
54
$0.isVisible && $0.isOnActiveSpace && $0.canBecomeMain
32
$0.isVisible && $0.canBecomeMain
83
closing the island hands the keyboard to the frontmost regular window on this Space
48
a shelf tile dragged out never closes the island
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
62
            self.heldDrag = false
            self.collapse()

34
            self.heldDrag = false

92
a tile that stays out closes the island on either display and lets the drag go on without it
56
a shelf drag closes the island before releasing its hold
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
62
            self.heldDrag = false
            self.collapse()

62
            self.collapse()
            self.heldDrag = false

92
a tile that stays out closes the island on either display and lets the drag go on without it
60
a shelf tile back inside the island keeps its close deadline
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
76
guard heldDrag, expanded, !pinned, windowHost?.containsHover(point) != true,
34
guard heldDrag, expanded, !pinned,
41
leaving again starts the close delay over
51
every move of a shelf drag restarts the close delay
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
55
        guard shelfDragExitWork == nil else { return }

36
        shelfDragExitWork?.cancel()

45
further moves outside keep the first deadline
52
a late shelf close ignores a drag that already ended
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
76
guard self.heldDrag, self.expanded, !self.pinned, !self.keepsWorkingSurface,
61
guard self.expanded, !self.pinned, !self.keepsWorkingSurface,
57
a drag that ends before the delay leaves the island alone
48
a drag from another shelf moves the island aside
5
notch
51
Sources/Vorssaint/Services/Shelf/ShelfService.swift
201
        guard !activeInternalDragIDs.isEmpty, let window = internalDragWindow,
              window === NotchService.shared.presentationWindow else { return }
        NotchService.shared.shelfDragMoved
103
        guard !activeInternalDragIDs.isEmpty else { return }
        NotchService.shared.shelfDragMoved
70
only a drag from the island, while it lasts, can move the island aside
37
emoji family offers unsupported tones
5
emoji
59
Sources/Vorssaint/Services/CommandBar/CommandBarEmoji.swift
64
scalar.value != 0x1F46A && scalar.properties.isEmojiModifierBase
37
scalar.properties.isEmojiModifierBase
65
family stays unchanged instead of offering unsupported skin tones
34
one-off emoji skips usage learning
5
emoji
61
Sources/Vorssaint/Services/CommandBar/CommandBarService.swift
44
                self.recordUsage(of: entry)

0

63
a one-off tone records exactly one use under the original emoji
59
one-off emoji learns the action field instead of its search
5
emoji
61
Sources/Vorssaint/Services/CommandBar/CommandBarService.swift
34
        case .argument, .actions:

24
        case .argument:

61
a one-off tone learns the search saved before opening actions
54
output switches reuse another device's volume baseline
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
82
                self.volumeBaseline = nil
                self.muteBaseline = nil

0

80
switching output never replaces its connection notice with stored volume or mute
53
volume observation reads partially published controls
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
81
.receive(on: DispatchQueue.main)
            .sink { [weak self, weak mixer] _ in
36
.sink { [weak self, weak mixer] _ in
80
switching output never replaces its connection notice with stored volume or mute
45
device alerts return to the fixed level width
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
114
func fitted(_ content: CGFloat) -> CGFloat { min(maximum, max(Self.minimumWing, ceil(content) + 16 + cameraGap)) }
50
func fitted(_ content: CGFloat) -> CGFloat { 112 }
56
power labels and connection status fit beside their icon
57
levels return to a fixed wing with empty black at the end
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
51
let wing = ceil(Self.levelInset + 18 + 8 + leading)
22
let wing: CGFloat = 80
72
a level's wings fit its mark and reading, with no empty black at the end
51
a banner's short side takes its longer side's width
5
notch
63
Sources/Vorssaint/Services/Notch/NotchNotificationSupport.swift
73
return NotchNoticeWings(leading: fitted(title), trailing: fitted(detail))
98
return NotchNoticeWings(leading: fitted(max(title, detail)), trailing: fitted(max(title, detail)))
58
a one-word message leaves no band of empty black beside it
45
device alert window ignores its content width
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
91
guard noticeExpanded else { return geometry.noticeSize(wings: notice.wings(in: geometry)) }
52
guard noticeExpanded else { return geometry.notice }
69
a device notice widens the actual presentation toward its longer name
45
a lopsided notice stays centred on the camera
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
102
        if let notice { return noticeExpanded ? 0 : geometry.noticeShift(notice.wings(in: geometry)) }
34
        if let notice { return 0 }
69
a device notice widens the actual presentation toward its longer name
28
Nothing loses its music gate
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
58
            && (choice != .none || companionOccupiesRest)

0

104
selecting Nothing retracts already visible music and stops its reader with cached playback still present
40
resting music bypasses automatic opt-out
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
58
if showsMusicActivity(isPlaying: isPlaying, in: defaults),
13
if isPlaying,
76
disabled automatic music stops the reader even when resting content is Music
39
resting music retains a disabled reader
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
89
                && (NotchSupport.watchesMusicActivity() || NotchSupport.routes(.track))))
129
                && (NotchSupport.idleContent() == .music || NotchSupport.watchesMusicActivity() || NotchSupport.routes(.track))))
76
disabled automatic music stops the reader even when resting content is Music
42
closing music retains its on-demand reader
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
109
        removeEventMonitors()
        syncVisibleConsumers()
        closeCapture?()
    }

    func toggle()
78
        removeEventMonitors()
        closeCapture?()
    }

    func toggle()
87
closing manually opened controls stops the reader and never leaves a music strip behind
62
a hidden island set to show activity stays out of sight for it
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
173
            && !(NotchSupport.hiddenShowsActivity() && (notice != nil
                || compactActivity != nil && (geometry.isNotched || geometry.compactSideRoom != nil)))

0

81
an activity brings a hidden island into view only when it is set to show activity
80
a hidden island with no room to draw its activity stops watching for the pointer
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
103
                || compactActivity != nil && (geometry.isNotched || geometry.compactSideRoom != nil)))

44
                || compactActivity != nil))

106
with no room beside a simulated cutout, a hidden island set to show activity still opens under the pointer
52
a hidden island set to show activity refuses notices
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
90
        acceptsSystemFeedback && (!hiddenUntilHover || NotchSupport.hiddenShowsActivity())
50
        acceptsSystemFeedback && !hiddenUntilHover
75
a hidden island takes notices while it waits only when set to show activity
52
copies of a hidden island hide the activity it shows
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
116
        let hidesAtRest = NotchSupport.hidesUntilHover() && (activity == nil || !NotchSupport.hiddenShowsActivity())
56
        let hidesAtRest = NotchSupport.hidesUntilHover()
73
copies of a hidden island set to show activity draw the activity it shows
62
a hidden island set to show activity stops measuring the menus
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
103
        let wanted = running && !suspended && (!hiddenUntilHover || NotchSupport.hiddenShowsActivity())
63
        let wanted = running && !suspended && !hiddenUntilHover
86
a hidden island set to show activity keeps measuring the menus for an activity to come
56
a hidden island set to show activity stops reading music
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
73
            || ((!hiddenUntilHover || NotchSupport.hiddenShowsActivity())
35
            || ((!hiddenUntilHover)
93
paused and out of sight, a hidden island set to show activity keeps reading for the next song
36
the companion visits a hidden island
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
79
        showsSystemFeedback && !hiddenUntilHover && (returning || !mascotInBar)
58
        showsSystemFeedback && (returning || !mascotInBar)
82
a hidden island set to show activity hosts no companion visit with nothing to show
46
a companion out of sight yields to an activity
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
84
            mascotRestedInView = mascotRestsInView && !expanded && !hiddenUntilHover
63
            mascotRestedInView = mascotRestsInView && !expanded
83
an activity bringing a hidden island into view finds no companion there to fade out
44
the display hint ignores the pointer choices
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
72
        if preference == .pointer || preference == .all { return true }

0

53
the pointer can take the island to a monitor: pointer
54
the display hint counts a camera-only setup as reached
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
60
        guard notched.contains(false) else { return false }

0

69
no display without a notch is reached when none is connected: pointer
60
the display hint reads a missing built-in display as reached
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
37
hasLid: hasLid) else { return false }
36
hasLid: hasLid) else { return true }
62
the built-in choice reaches no monitor while the lid is closed
75
the display hint shows only where the island already reaches those displays
5
notch
49
Sources/Vorssaint/UI/Settings/NotchSettings.swift
53
if enabled, !NotchService.reachesDisplayWithoutNotch(
52
if enabled, NotchService.reachesDisplayWithoutNotch(
109
the Displays without a notch card offers All displays only while the chosen display keeps the island off them
73
a simulated cutout hidden in full screen ignores the hover set to open it
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
79
guard running, !suspended, !hiddenAtRestInFullscreen || watchesHiddenHover else
57
guard running, !suspended, !hiddenAtRestInFullscreen else
77
hovering a simulated cutout hidden in full screen opens it as hover is set to
72
a simulated cutout hidden in full screen opens only over its bare cutout
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
73
in: self.watchesHiddenHover ? self.geometry.collapsed : self.surfaceSize)
71
in: self.hiddenUntilHover ? self.geometry.collapsed : self.surfaceSize)
77
hovering a simulated cutout hidden in full screen opens it as hover is set to
68
a simulated cutout hidden in full screen stops following the pointer
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
79
        guard running, !suspended, watchesHiddenHover, windowHost != nil else {
77
        guard running, !suspended, hiddenUntilHover, windowHost != nil else {
77
a simulated cutout hidden in full screen keeps one pair of movement observers
86
a simulated cutout hidden in full screen follows the pointer with fullscreen hover off
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
58
captureControls == nil
            && hoverOpeningEnabled)
23
captureControls == nil)
84
a simulated cutout hidden in full screen waits for a shortcut when it opens on click
55
fullscreen hiding inherits the desktop hover preference
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
178
        hiddenInFullscreen ? UserDefaults.standard.bool(forKey: DefaultsKey.notchHoverInFullscreen)
            : UserDefaults.standard.bool(forKey: DefaultsKey.notchOpenOnHover)
72
        UserDefaults.standard.bool(forKey: DefaultsKey.notchOpenOnHover)
91
fullscreen hiding blocks hover unless separately enabled, on every display and opening mode
65
moves over an island hidden in full screen hold its timed capture
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
57
        if !watchesHiddenHover { captureHover?(entered) }
55
        if !hiddenUntilHover { captureHover?(entered) }
99
moves followed over a simulated cutout hidden in full screen leave a held capture's dismissal alone
65
the software route keeps the picture dimmed when it is turned off
16
software-dimming
58
Sources/Vorssaint/Services/Display/BrightnessService.swift
927
        guard !preferred else {
            refresh(force: true)
            return
        }
        // Handing the display back to DDC has to hand the picture back with
        // it. The scaled curve belongs to this app, and the level behind it
        // describes the gamma route, not the monitor: left in place they show
        // a dark screen the monitor's own controls cannot explain, and the
        // first write to the panel then dims what is already dimmed. The
        // curve goes back before the rebuild, so the probe reads a display
        // showing its own picture.
        stateLock.lock()
        lastApplied[id] = nil
        levelKnownAt[id] = nil
        stateLock.unlock()
        workQueue.async { [weak self] in
            guard let self else { return }
            self.applySoftwareDim(id, value: 1)
            DispatchQueue.main.async { [weak self] in self?.refresh(force: true) }
        }

29
        refresh(force: true)

63
the picture goes back to its own curve when the choice goes off
43
a timed session hands over on one condition
10
keep-awake
49
Sources/Vorssaint/Services/KeepAwakeManager.swift
216
        guard KeepAwakeAutomationSupport.conditionsSatisfied(
                matching: matches,
                enabled: enabled,
                requireAll: automationRequiresAllConditions()) else { return false }

53
        guard !matches.isEmpty else { return false }

70
a timer running out on battery hands nothing over to an All automation
50
lid sleep ignores a display connection in progress
10
keep-awake
59
Sources/Vorssaint/Services/KeepAwakeAutomationSupport.swift
60
return appliesToLid && assertion["AssertLevel"] as? Int != 0
12
return false
62
a live monitor transition overrides a stale allowed lid policy
36
lid sleep forgets to retry a refusal
10
keep-awake
49
Sources/Vorssaint/Services/KeepAwakeManager.swift
66
guard result != kIOReturnSuccess, attemptsLeft > 1 else { return }
27
guard false else { return }
55
a refused lid sleep retries until the system accepts it
42
match mode labels grow back into sentences
11
preferences
45
Sources/Vorssaint/Core/KeepAwakeStrings.swift
57
        matchAny: "L’une",
        matchAll: "Toutes",

93
        matchAny: "N’importe quelle condition",
        matchAll: "Toutes les conditions",

44
fr: the match mode labels fit the panel card
40
recording metadata rebases after startup
9
recording
57
Sources/Vorssaint/Services/Recorder/RecorderSupport.swift
46
return timeline.eventTime(time, since: origin)
52
return timeline.eventTime(time, since: origin + 0.3)
98
stored pointer, click and typing markers align with decoded video after delayed startup and pauses
48
microphone returns to its changing native format
9
recording
56
Sources/Vorssaint/Services/Recorder/RecorderWriter.swift
92
let interleaved = Self.interleavedAudioSample(sampleBuffer, converter: &microphoneConverter)
40
let interleaved = Optional(sampleBuffer)
49
writer dropped required microphone fixture sample
50
system audio returns to its changing native format
9
recording
56
Sources/Vorssaint/Services/Recorder/RecorderWriter.swift
93
let interleaved = Self.interleavedAudioSample(sampleBuffer, converter: &systemAudioConverter)
40
let interleaved = Optional(sampleBuffer)
50
writer dropped required systemAudio fixture sample
46
GIF chunk lets the previous frame show through
8
recorder
59
Sources/Vorssaint/Services/Recorder/RecorderGIFWriter.swift
57
                    || Self.hasTransparency(pending[0]) {
30
                    || false {
56
chunk boundaries never let an earlier frame show through
36
window recording hears the whole Mac
8
recorder
63
Sources/Vorssaint/Services/Recorder/ScreenRecorderService.swift
66
RecorderSystemAudioTap.make(hearing: Self.windowOwner(of: region))
41
RecorderSystemAudioTap.make(hearing: nil)
81
a window recording hears the app that owns the window, found by its window number
37
app tap gives up before the app plays
8
recorder
64
Sources/Vorssaint/Services/Recorder/RecorderSystemAudioTap.swift
63
continuation.resume(returning: aggregateID != 0 || awaitingApp)
48
continuation.resume(returning: aggregateID != 0)
83
an app's tap waits for the app's first audio process and never holds this app's own
44
waiting tap is built on every process change
8
recorder
64
Sources/Vorssaint/Services/Recorder/RecorderSystemAudioTap.swift
32
            awaitingApp = false

0

80
a waiting tap is built once, by the first change that brings its app's processes
41
rebuilt app tap keeps the ID it gave back
8
recorder
64
Sources/Vorssaint/Services/Recorder/RecorderSystemAudioTap.swift
83
        // The HAL may hand this ID to another tap from here on.
        tapID = 0

65
        // The HAL may hand this ID to another tap from here on.

45
a rebuilt app tap forgets the ID it gave back
66
window recording holds its app tap to sound from before it existed
8
recorder
63
Sources/Vorssaint/Services/Recorder/ScreenRecorderService.swift
39
hearsOneApp: tap?.hearsOneApp == true,

20
hearsOneApp: false,

89
an app's tap made again mid recording keeps its trust when the stream's sound predates it
38
app tap that never ran keeps its trust
8
recorder
63
Sources/Vorssaint/Services/Recorder/ScreenRecorderService.swift
72
        tap.ranPipeline ? streamHeardSinceTap.value : streamHeard.value

34
        streamHeardSinceTap.value

75
an app's tap that never ran is held to all of the stream's sound, as before
30
silent app tap keeps its trust
8
recorder
57
Sources/Vorssaint/Services/Recorder/RecorderSupport.swift
89
        return time > CMClockMakeHostTimeFromSystemUnits(pipelineStart) + appTapSettling

21
        return false

99
a trusted app tap that stays silent through sound the stream heard after it started loses its trust
33
app tap reports no pipeline start
8
recorder
64
Sources/Vorssaint/Services/Recorder/RecorderSystemAudioTap.swift
51
var pipelineStart: UInt64 { pipelineStarted.value }
31
var pipelineStart: UInt64 { 0 }
89
the tap marks when each pipeline starts, reports it and forgets it when the pipeline goes
46
display recording waits for its tap's pipeline
8
recorder
57
Sources/Vorssaint/Services/Recorder/RecorderSupport.swift
47
        guard hearsOneApp else { return true }

0

80
display and area recordings hold the tap to all of the stream's sound, as before
30
long GIF copies its whole data
8
recorder
62
Sources/Vorssaint/Services/Recorder/RecorderGIFClipboard.swift
37
        if bytes <= inlineByteLimit {
17
        if true {
55
a GIF past the inline limit is copied as its file alone
35
one undecodable frame fails the GIF
8
recorder
58
Sources/Vorssaint/Services/Recorder/RecorderExporter.swift
73
                let decoded = try? await generator.image(at: time).image

180
                guard let decoded = try? await generator.image(at: time).image else {
                    return cancelled.isCancelled ? .cancelled : .readFailed
                }

44
a GIF exports past frames that do not decode
49
export progress redraws the editor on every frame
8
recorder
58
Sources/Vorssaint/Services/Recorder/RecorderExporter.swift
84
        guard value - lastValue >= Self.step, now - lastTime >= Self.interval else {
25
        guard true else {
61
video export progress reaches the editor a few times a second
39
missing feed loses fallback requirement
11
app-updates
64
Sources/Vorssaint/Services/AppUpdates/AppUpdateFeedSupport.swift
60
return Findings(catalogFallbackPaths: Set(apps.map(\.path)))
17
return Findings()
80
manifest 404 missing: only usable catalog coverage clears a missing-feed warning
34
current catalog app loses coverage
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
65
if !isUncomparable(app.version) { checkedPaths.insert(app.path) }
91
if isNewer(versionCore(entry.version), than: app.version) { checkedPaths.insert(app.path) }
80
manifest 404 current: only usable catalog coverage clears a missing-feed warning
33
ambiguous catalog claims coverage
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
71
guard matches.count == 1, let entry = matches.first else { return nil }
69
guard !matches.isEmpty, let entry = matches.first else { return nil }
82
manifest 404 ambiguous: only usable catalog coverage clears a missing-feed warning
42
a build after a dash reports a current app
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
101
let release = catalogRelease(latest, installedVersion: app.version, installedBuild: app.buildVersion)
20
let release = latest
73
a build after a dash is left out when the bundle reports only its release
38
a short number after a dash is dropped
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
40
guard build.count >= 3, isNumber(build),
22
guard isNumber(build),
78
only a dotted release followed by a build number loses the part after its dash
37
a further installed number is ignored
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
202
              parts(of: installed).dropFirst(releaseParts.count).allSatisfy({
                  $0.allSatisfy(\.isNumber) && stripLeadingZeros($0).isEmpty
              }) else { return catalogVersion }
49
              true else { return catalogVersion }
93
a bundle that reports its own dash or further number, and a dated version, are compared whole
41
a template bundle reports catalog updates
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
132
        if reportsPlaceholderVersion(app) {
            return compare(release, versionCore(app.version)) != .orderedSame
        }

0

92
a bundle still carrying the template version and build is named, neither updated nor current
39
a coarse bundle reports catalog updates
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
89
&& zip(installedParts, catalogParts).allSatisfy { compareDigits($0, $1) == .orderedSame }
8
&& false
101
a bundle that reports only the front of a longer catalog number is named, neither updated nor current
45
a different release reads as unreported parts
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
89
&& zip(installedParts, catalogParts).allSatisfy { compareDigits($0, $1) == .orderedSame }
0

63
a different release, or one more short part, is still an update
39
one more short part reads as unreported
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
68
return (catalogParts.count >= installedParts.count + 2 || addsBuild)
63
return (catalogParts.count > installedParts.count || addsBuild)
63
a different release, or one more short part, is still an update
43
a short dash suffix reports catalog updates
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
47
return (1...2).contains(suffix.count) && suffix
22
return false && suffix
75
a short number after a dash the bundle never shows is named for its release
49
a newer release before a dash reads as unreported
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
59
            && compare(release, installed) == .orderedSame

0

68
a short number after a dash can be a fix release, so it still counts
41
uncomparable apps never reach the service
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
74
,
                            uncomparableApps: findings.uncomparableApps)
1
)
84
a catalog match with an uncomparable version reaches the service named, not as a row
35
uncomparable apps are not published
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
57
        self.uncomparableAppNames = uncomparableAppNames

0

83
an app whose version cannot be compared is named without a row, a count or a notice
50
a newer build of the same release reads as current
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
73
           compareDigits(String(build), ownBuild) == .orderedDescending {
18
           false {
95
a bundle that numbers its builds like the catalog still shows a newer build of the same release
62
a first release that repeats its version reads as the template
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
86
            && app.buildVersion.trimmingCharacters(in: .whitespacesAndNewlines) == "1"
74
            && compare(versionCore(app.buildVersion), "1") == .orderedSame
93
a first release whose build repeats its version is still compared, not taken for the template
54
a missing feed ignores the catalog's uncompared answer
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
85
resolvingCatalogFallback(checkedPaths: catalog.answeredPaths, candidates: candidates)
84
resolvingCatalogFallback(checkedPaths: catalog.checkedPaths, candidates: candidates)
90
a missing feed answered by an uncomparable catalog match is not also reported as unchecked
43
an app its own feed compared is still named
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
87
AppUpdatesSupport.uncheckedAppNames(uncomparableApps, checkedPaths: feeds.checkedPaths)
71
AppUpdatesSupport.uncheckedAppNames(uncomparableApps, checkedPaths: [])
62
an app its own feed compared is not also named as not compared
53
a scan names uncompared apps without asking the feeds
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
81
uncomparableAppNames: onlineResult.uncomparableAppNames(coveredBy: resolvedFeed),
64
uncomparableAppNames: onlineResult.uncomparableApps.map(\.name),
83
a scan hands both catalog answers to the feeds and names only apps no feed compared
47
a build that is the catalog's number is ignored
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
65
            if buildMatchesCatalog(app, catalogVersion: latest) {
22
            if false {
68
a bundle whose build is the catalog's whole number counts as current
48
a short build stands in for the catalog's number
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
86
        return isSpecific(build) && isSpecific(catalogVersion)
            && compare(
23
        return compare(
82
a newer catalog number, or a short build, is still compared with the shown version
46
a build counter stands in for a catalog number
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
28
(digits >= 5 || (digits >= 3
28
(digits >= 3 || (digits >= 3
82
a newer catalog number, or a short build, is still compared with the shown version
63
a build the bundle does not show stands in for a catalog number
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
29
&& shown.contains(numbers[0])
7
&& true
82
a newer catalog number, or a short build, is still compared with the shown version
42
a build number the bundle shows is ignored
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
29
&& shown.contains(numbers[0])
8
&& false
68
a bundle whose build is the catalog's whole number counts as current
66
a trailing zero lets a build stand in for a shorter catalog number
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
63
        return isSpecific(build) && isSpecific(catalogVersion)

33
        return isSpecific(build)

82
a newer catalog number, or a short build, is still compared with the shown version
53
a dotted build is compared without the bundle's build
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
34
        return "\(shown).\(build)"
26
        return app.version
101
a build written as one more dotted number is current when the bundle's own build is the same or later
41
any bundle build completes a dotted build
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
99
stripLeadingZeros(build).count == stripLeadingZeros(catalogBuild).count else { return app.version }
32
true else { return app.version }
62
a build number the bundle never shows is named for its release
49
an update check ignores the bundle's dotted build
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
88
guard isNewer(release, than: installedNumber(app, against: release)) else { return nil }
61
guard isNewer(release, than: app.version) else { return nil }
101
a build written as one more dotted number is current when the bundle's own build is the same or later
38
an unreported build reads as an update
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
68
return (catalogParts.count >= installedParts.count + 2 || addsBuild)
55
return (catalogParts.count >= installedParts.count + 2)
62
a build number the bundle never shows is named for its release
47
a short extra part reads as an unreported build
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
67
&& stripLeadingZeros(catalogParts[installedParts.count]).count >= 3
67
&& stripLeadingZeros(catalogParts[installedParts.count]).count >= 1
84
one more short part, also before a dash build, and a newer release are still updates
45
a version without a number reads as an update
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
88
        guard versionCore(app.version).contains(where: \.isNumber) else { return true }

0

75
a bundle version with no number in it is named, neither updated nor current
42
a version of only zeros reads as an update
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
79
        compare(versionCore(app.version), "0") == .orderedSame
            || (
30
        false
            || (
95
a version of only zeros is named unless the catalog lists the same, and 0.0.1 is still compared
32
a commit hash reads as an update
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
63
        let catalogVersion = withoutBuildLabel(catalogVersion)

0

89
a commit hash after a dash, or build metadata after a plus, is left out of the comparison
40
a short hex label reads as a commit hash
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
38
let isHash = label.count >= 7 && label
38
let isHash = label.count >= 1 && label
124
a newer release in front of a hash or a newer build after a plus still counts, and a short or worded label is compared whole
38
a build after a plus is dropped unread
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
70
? String(version[..<plus]) + "-" + metadata : String(version[..<plus])
53
? String(version[..<plus]) : String(version[..<plus])
124
a newer release in front of a hash or a newer build after a plus still counts, and a short or worded label is compared whole
48
a short dotted part completes the bundle's build
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
81
let catalogBuild = releaseParts.last, stripLeadingZeros(catalogBuild).count >= 3,
81
let catalogBuild = releaseParts.last, stripLeadingZeros(catalogBuild).count >= 1,
75
an older build of the same release, or an older release, is still an update
51
a full build after a dash is read as another number
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
84
        if ownParts.count == releaseParts.count + 1, ownParts.allSatisfy(isNumber),

49
        if false, ownParts.allSatisfy(isNumber),

75
an older build of the same release, or an older release, is still an update
45
a build in the catalog's form is not compared
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
51
        if buildParts.count == releaseParts.count,

18
        if false,

75
an older build of the same release, or an older release, is still an update
36
Positron's own release is never read
7
updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesSupport.swift
51
let version = fields["positronVersion"] as? String,
43
let version = fields["version"] as? String,
98
Positron's own release is read from its product file, and other products keep their bundle version
39
the scan ignores Positron's own release
11
app-updates
61
Sources/Vorssaint/Services/AppUpdates/AppUpdatesService.swift
37
version: product?.version ?? version,
17
version: version,
90
the scan reads Positron's own release from its product file and leaves other bundles alone
33
switcher ignores resized viewport
8
switcher
48
Sources/Vorssaint/UI/Switcher/SwitcherView.swift
280
                        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { _ in
                            DispatchQueue.main.async {
                                revealSelection(in: proxy, animated: false)
                            }
                        }
0

51
previews search/narrowed without changing selection
42
paused silence writes off the resumed play
5
notch
61
Sources/Vorssaint/Services/Notch/NotchAudioLevelService.swift
59
        if stopWork == nil { silence.giveUp(on: identity) }
36
        silence.giveUp(on: identity)
69
silence heard during the pause grace does not write the next play off
58
resumed play keeps a reader still reporting paused silence
5
notch
61
Sources/Vorssaint/Services/Notch/NotchAudioLevelService.swift
67
        guard readerPID != pid || resumeBeforeSound else { return }
46
        guard readerPID != pid else { return }
73
a delayed silence report from the pause cannot write off the resumed play
35
switcher loses replacement identity
8
switcher
48
Sources/Vorssaint/UI/Switcher/SwitcherView.swift
77
                        .onChange(of: appWindows.map(\.element.id)) { _, _ in
65
                        .onChange(of: appWindows.count) { _, _ in
51
previews boundary close/next app at unchanged index
36
secure input still takes ⌘Tab over
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
53
        guard !secureInputEnabled else { return [] }

0

86
while Secure Event Input hides every key from the tap, ⌘Tab and ⌘` stay with macOS
39
the live take-over ignores secure input
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
109
                secureInputEnabled: IsSecureEventInputEnabled() && secureInputHotKeys.isEmpty && !capturing,

43
                secureInputEnabled: false,

70
the live take-over and launch recovery both pass the secure input flag
44
secure input turning on keeps the keys taken
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
160
        applyNativeHotkeySuppressionIfTapLive()
        if secureInputHotKeys.isEmpty, !routeLock.withLock({ routeCapturing }) { restoreNativeHotkeys() }
    }

54
        applyNativeHotkeySuppressionIfTapLive()
    }

92
macOS keeps its switcher keys under secure input only while no Carbon stand-in is registered
38
a hand-back keeps the Carbon stand-ins
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
128
        unregisterSecureInputHotKeys()
        SystemShortcutTakeover.setWanted([], for: SystemShortcutTakeover.switcherSource)

89
        SystemShortcutTakeover.setWanted([], for: SystemShortcutTakeover.switcherSource)

56
every hand-back to macOS also drops the Carbon stand-ins
45
a stand-in press replays outside secure input
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
47
            guard IsSecureEventInputEnabled(),

24
            guard true,

101
a stand-in press replays through the tap's own routing on the tap thread, and only under secure input
39
the stand-ins skip the backward variant
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
52
            if shortcut.shiftIsNavigationModifier {

23
            if false {

75
under secure input Carbon stands in for ⌘Tab, ⇧⌘Tab, ⌘` and ⇧⌘`
43
the secure input note ignores the stand-ins
14
switcher-model
52
Sources/Vorssaint/UI/Settings/SwitcherSettings.swift
56
secureInput.holder != .off, !switcherCoversSecureInput {
28
secureInput.holder != .off {
94
Settings explains the macOS switcher under secure input only when no Carbon stand-in covers it
43
the stand-ins omit the all-windows shortcut
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
99
        for shortcut in [appsShortcut, windowShortcut] + [allWindowsShortcut].compactMap({ $0 }) {

57
        for shortcut in [appsShortcut, windowShortcut] {

86
every suppressed native key has a Carbon replacement when all windows owns Command-Tab
47
the stand-ins remain registered while recording
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
73
        canStartSession && !capturingShortcut && takeOverSystemShortcuts

51
        canStartSession && takeOverSystemShortcuts

67
Carbon yields during recording, disablement and failed registration
52
a delayed Carbon press forgets the released modifier
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
61
        if isSecureInputReplay { observeModifiers(flags()) }

47
        if false { observeModifiers(flags()) }

88
a delayed Carbon press commits without showing a panel after modifier-up preceded replay
48
secure input action guards skip shifted commands
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
101
            guard modifiers.intersection(shortcut.modifiers) == shortcut.modifiers else { continue }

130
            guard modifiers.intersection(shortcut.modifiers) == shortcut.modifiers, !modifiers.contains(.shift) else { continue }

77
secure sessions swallow Q/W including shifted and extra-modifier combinations
52
a failed Carbon registration claims partial coverage
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
103
                for value in registrations.values { unregister(value.ref) }
                return nil

113
                for value in registrations.values { unregister(value.ref) }
                return registrations

85
a failed Carbon registration releases every earlier reference and reports no coverage
39
recording leaves Carbon triggers active
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
56
        if capturing { unregisterSecureInputHotKeys() }

0

78
recording releases Carbon but keeps native keys out of the focused field's way
43
a secure session opens without guarding Q/W
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
70
        guard guardSecureInputActions(for: requested.shortcut) else {

26
        guard true else {

79
the live session guards Q/W before enumeration and consumes them without replay
54
Carbon guards Q/W only after the round-trip to the tap
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
63
        guard guardSecureInputActions(for: accepted.shortcut),

20
        guard true,

78
the Carbon callback guards Q/W before the round-trip to the tap can be delayed
52
a stale replay releases the next session's ownership
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
51
        guard contains(generation) else { return }

41
        guard hasPending else { return }

72
completion of a cancelled replay never releases a newer session's guards
61
a replacement Carbon trigger keeps only the old action guards
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
72
              guardSecureInputActions(for: accepted.requestedShortcut),

0

78
the Carbon callback guards Q/W before the round-trip to the tap can be delayed
29
switcher follows window count
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
46
: min(2, max(windowCount, maximumWindowCount))
21
: min(2, windowCount)
64
App Switcher keeps short icon rows stationary when changing apps
46
one entry per app hops to a fullscreen desktop
14
switcher-model
58
Sources/Vorssaint/Services/Switcher/WindowEnumerator.swift
63
                return isOnHiddenSpace(windowID)
            })
43
                return false
            })
89
one entry per app keeps the window here over a later fullscreen window on another desktop
37
icon row hops to a fullscreen desktop
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
41
$0.pid == item.pid && !$0.isOnHiddenSpace
18
$0.pid == item.pid
98
current-desktop icon row picks the app's window here over its fullscreen window on another desktop
41
icon row steps ignore the current desktop
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
179
                                                              wrapping: wrapping,
                                                              currentSpaceOnly: currentSpaceOnly)
81
                                                              wrapping: wrapping)
101
the icon row's first selection, app steps, icon clicks and edge hover share the current-desktop entry
48
a slow permission check lets the capture through
8
switcher
66
Sources/Vorssaint/Services/Switcher/WindowServerCaptureQueue.swift
69
            let prompt = answered - asked < Self.slowPermissionCheck

30
            let prompt = true

66
a slow permission check keeps the capture from reaching the system
50
capture backoff never resets after a quick capture
8
switcher
66
Sources/Vorssaint/Services/Switcher/WindowServerCaptureQueue.swift
65
            } else {
                slowTurns = 0
            }

14
            }

88
a quick capture resets the backoff, so the next slow turn pauses for half a minute again
42
a turn given up after its check stays open
8
switcher
66
Sources/Vorssaint/Services/Switcher/WindowServerCaptureQueue.swift
73
            lock.withLock { turnStartedAt = nil }
            return nil

23
            return nil

73
a turn given up after its check closes, so later captures are not refused
43
a refused turn keeps its place in the count
8
switcher
66
Sources/Vorssaint/Services/Switcher/WindowServerCaptureQueue.swift
70
                        self.lock.withLock { self.pendingCount -= 1 }

0

77
background warming captures again once cancelled requests have left the queue
40
captures skip the Screen Recording check
8
switcher
63
Sources/Vorssaint/Services/Switcher/WindowPreviewProvider.swift
149
    private static let windowServerCaptures = WindowServerCaptureQueue(
        checkPermission: WindowServerCaptureQueue.screenRecordingCheck ?? {})
72
    private static let windowServerCaptures = WindowServerCaptureQueue()
51
the shared capture queue asks tccd before its turns
41
thumbnails capture with sleeping displays
8
switcher
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
31
            && !displaysAsleep

1


82
no thumbnail is captured for another account, a locked screen or sleeping displays
63
Watch reads through a pause instead of keeping its last reading
5
notch
56
Sources/Vorssaint/Services/Notch/NotchWatchService.swift
71
        guard !WindowPreviewProvider.capturesArePaused else { return }

0

52
Watch still waits out paused captures before reading
61
Watch calls a window hidden when its own turn paused captures
5
notch
56
Sources/Vorssaint/Services/Notch/NotchWatchService.swift
94
            if !WindowPreviewProvider.capturesArePaused, state != .hidden { state = .hidden }

52
            if state != .hidden { state = .hidden }

78
a capture refused because captures just paused does not call the window hidden
46
Watch reads a region outside the capture turns
5
notch
56
Sources/Vorssaint/Services/Notch/NotchWatchService.swift
101
            image = await WindowPreviewProvider.captureViaScreenCaptureKit { await region?.image() }

42
            image = await region?.image()

87
Watch's ScreenCaptureKit readings take a capture turn and wait for the displays to wake
22
invalid numeric result
7
harness
21
Tests/TestSuite.swift
116
actual.isFinite && expected.isFinite && tol.isFinite && tol >= 0
                   && abs(actual - expected) <= tol
31
!(abs(actual - expected) > tol)
38
every invalid numeric comparison fails
18
invalid saved zoom
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotSupport.swift
42
guard requested.isFinite else { return 1 }
50
guard requested.isFinite else { return requested }
49
an invalid saved magnifier zoom falls back safely
51
a posted Command-C closes the editor under a stroke
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotSupport.swift
64
            && now - lastPointerActivity < editorPostedCopyGrace
44
            && now - lastPointerActivity < 0
86
a Command-C another app posts as a canvas drag ends does not copy and close the editor
24
missing recording action
8
launcher
64
Sources/Vorssaint/Services/QuickTools/QuickLauncherService.swift
53
                ScreenRecorderService.shared.toggle()
56
                // ScreenRecorderService.shared.toggle()
56
screenRecorder executes the intended action exactly once
24
incorrect recording icon
8
launcher
58
Sources/Vorssaint/UI/QuickLauncher/QuickLauncherView.swift
83
case .screenRecorder: return recorder.isRecording ? "stop.circle" : "record.circle"
44
case .screenRecorder: return "record.circle"
40
an active recording tile offers stopping
19
missing translation
12
localization
43
Sources/Vorssaint/Core/FeatureStrings.swift
113
shortcutHint: "Clique numa linha para colar no app anterior. ⌘+clique seleciona várias; ⌘C copia sem colar."
16
shortcutHint: ""
45
clipboard/pt-BR: missing text in shortcutHint
26
unsafe argument comparison
7
harness
29
Tests/LocalizationTests.swift
40
actual?.arguments == expected?.arguments
72
actual?.arguments.values.sorted() == expected?.arguments.values.sorted()
70
localization validation detects missing text and unsafe argument swaps
40
unreachable window visibility preference
11
screenshots
67
Sources/Vorssaint/Services/QuickTools/ScreenshotCapturePolicy.swift
123
        honoursVisibilityPreference
            ? workflowWindowIDs
            : workflowWindowIDs.union(contentWindowIDs)
49
        workflowWindowIDs.union(contentWindowIDs)
49
a screenshot protects only the surfaces taking it
54
island preference overrides a caller that keeps it out
11
screenshots
67
Sources/Vorssaint/Services/QuickTools/ScreenshotCapturePolicy.swift
84
        return excluded.subtracting(islandWindowIDs.subtracting(protectedWindowIDs))
52
        return excluded.subtracting(islandWindowIDs)
77
a caller that protects the island keeps it out even when it shows in captures
43
capture controls photographed in the island
11
screenshots
67
Sources/Vorssaint/Services/QuickTools/ScreenshotCapturePolicy.swift
80
        guard showsCaptureTool, let mainWindowID else { return islandWindowIDs }
62
        guard let mainWindowID else { return islandWindowIDs }
82
the island at rest, or open on a page, is in the picture when it shows in captures
48
tool switch keeps a stale picture of own windows
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotSupport.swift
143
                && hideVorssaintWindows == other.hideVorssaintWindows
                && keepsContentWindowsOut == other.keepsContentWindowsOut
69
                && hideVorssaintWindows == other.hideVorssaintWindows
110
switching between recording and screenshot, text or color refreshes the picture and pickable windows both ways
35
capture accepts a refreshing source
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
35
        sourceRefreshPending = true
36
        sourceRefreshPending = false
83
pending refresh rejects region, window, full-screen, repeat and color confirmations
31
capture reuses a failed display
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
78
guard !freeze || panels.allSatisfy({ frozenImages[$0.displayID] != nil }) else
15
guard true else
49
missing refreshed display closes selection safely
38
old loupe overwrites the selected tool
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
72
guard let self, !self.finished, self.sourceGeneration == generation else
35
guard let self, !self.finished else
70
a previous tool's delayed live loupe cannot replace the current source
40
full-screen action loses its first click
11
screenshots
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
32
        acceptsFirstClick = true
33
        acceptsFirstClick = false
93
the interactive full-screen host receives its first click while Dynamic Island owns key focus
52
clear capture surface passes a desktop press through
11
screenshots
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
35
        ignoresMouseEvents = false

0

91
the clear capture surface takes a press over the bare desktop instead of passing it through
46
leaving capture surface keeps taking the mouse
11
screenshots
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
56
        panels.forEach { $0.ignoresMouseEvents = true }

0

75
a capture surface leaving the screen stops taking the mouse before its fade
53
leaving capture surface lets go of the mouse too late
11
screenshots
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
74
        CATransaction.flush()
        panels.forEach { $0.orderOut(nil) }

44
        panels.forEach { $0.orderOut(nil) }

75
a capture surface leaving the screen stops taking the mouse before its fade
50
full-screen hover highlights the window underneath
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
57
                && !pointerIsOverFullScreenControl(point)
23
                && true
71
hovering the full-screen action suppresses the window capture highlight
50
island collapse moves a hovered full-screen action
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
37
        if fullScreenControlHovered {
18
        if false {
73
an island collapse cannot move the full-screen action while it is hovered
43
hidden full-screen action keeps stale hover
7
capture
73
Sources/Vorssaint/Services/QuickTools/ScreenshotSelectionController.swift
51
        if hidden { resetFullScreenControlHover() }
50
        if false { resetFullScreenControlHover() }
85
hiding a hovered full-screen action clears hover and applies deferred island geometry
47
lowered capsule overlaps the full-screen action
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
65
            geometry.screen, geometry.floatingDrop + size.height)
41
            geometry.screen, size.height)
90
a lowered capsule publishes its drop plus height so it cannot cover the full-screen action
43
full-screen action appears on every display
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotSupport.swift
82
        isAvailable && pointerOnDisplay && !selectionInProgress && !capturePending
62
        isAvailable && !selectionInProgress && !capturePending
105
the full-screen action stays on the pointer display and disappears as soon as selection or capture starts
26
overwrite unreadable notes
7
storage
59
Sources/Vorssaint/Services/QuickTools/ScratchpadStore.swift
43
        guard canSave else { return false }
46
        // guard canSave else { return false }
74
damaged scratchpad blocks subsequent saves of empty and nonempty documents
46
island forgets a preview stays until dismissed
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
50
        captureClosesOnCollapse = closeOnCollapse

0

84
capture controls detach a persistent preview before closing it after island takeover
58
hidden island tells a timed capture every move is an entry
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
120
        if !watchesHiddenHover { captureHover?(entered) }
        else if inside != wasInside { captureHover?(inside) }

31
        captureHover?(entered)

82
moves away from the hidden island never tell its timed capture the pointer entered
77
island hidden in full screen never pauses its timed capture under the pointer
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
61
        else if inside != wasInside { captureHover?(inside) }
79
        else if hiddenUntilHover, inside != wasInside { captureHover?(inside) }
90
the pointer reaching a simulated cutout hidden in full screen pauses its held capture once
38
companion hides from under the pointer
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
95
        if !now, mascotRestsInView, windowHost?.containsHover(NSEvent.mouseLocation) == true {

19
        if false {

70
it never hides while the pointer is on it, looking at it or petting it
41
confirmation switch stops hiding previews
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotSupport.swift
81
confirmationEnabled: defaults.bool(forKey: DefaultsKey.screenshotPreviewEnabled))
26
confirmationEnabled: true)
56
with confirmations off a successful action shows nothing
54
upload shortcut publishes an edited capture's original
11
screenshots
61
Sources/Vorssaint/Services/QuickTools/ScreenshotService.swift
97
        withholdLatestCapture()
        let editor = ScreenshotEditorController(capture: capture)
65
        let editor = ScreenshotEditorController(capture: capture)
54
a capture that went through an editor is not published
35
island link click publishes at once
11
screenshots
76
Sources/Vorssaint/Services/QuickTools/ScreenshotQuickPreviewController.swift
79
            shareMenuChrome(Menu { shareDurations } label: { shareMenuLabel },

114
            shareMenuChrome(Menu { shareDurations } label: { shareMenuLabel } primaryAction: { share(.saved()) },

55
the island's link button opens the durations on a click
46
clipboard highlight searches the whole preview
9
clipboard
66
Sources/Vorssaint/Services/Clipboard/ClipboardHistorySupport.swift
38
        let visible = excerpt(string)

29
        let visible = string

67
a long preview is searched and styled only as far as a row can show
42
clipboard highlight restyles the whole row
9
clipboard
66
Sources/Vorssaint/Services/Clipboard/ClipboardHistorySupport.swift
51
        var attributed = AttributedString(visible)

97
        var attributed = AttributedString(visible)
        attributed.foregroundColor = .primary

85
a highlighted row styles only its matches and leaves the rest to its text's modifiers
47
agent log written again in place goes unnoticed
6
agents
59
Sources/Vorssaint/Services/AgentUsage/AgentUsageStore.swift
110
            || (size > cursor.offset && !cursor.holdsWhatWasRead(descriptor: secured?.handle.fileDescriptor))

0

69
a log written again in place while the app runs is read again at once
44
agent progress keeps a log that started over
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
106
let kept = cursors.values.filter { $0.provider == .cursor || (!$0.restarted && $0.provider != .opencode) }
61
let kept = cursors.values.filter { $0.provider != .opencode }
79
a log replaced or written again while the app ran is left out of saved progress
44
a reverted Codex thread's log loses its turn
6
agents
59
Sources/Vorssaint/Services/AgentUsage/AgentUsageStore.swift
48
provider == .codex ? !state.codexSubagent : true
103
provider == .codex ? !state.codexSubagent && !(path as NSString).lastPathComponent.contains("_") : true
91
a reverted Codex thread goes on in its underscored log with its live turn, usage and limits
53
copied parent metadata takes over a Codex child's log
6
agents
63
Sources/Vorssaint/Services/AgentUsage/Harness/CodexReader.swift
60
            guard !state.codexHeaderRead else { return [] }

0

96
a Codex spawned log keeps its own metadata and owns no turn when its parent's is copied after it
31
a Codex memory task owns a turn
6
agents
63
Sources/Vorssaint/Services/AgentUsage/Harness/CodexReader.swift
56
source?["subagent"] != nil || source?["internal"] != nil
26
source?["subagent"] != nil
95
a Codex memory log keeps its own metadata and owns no turn when its parent's is copied after it
53
a Codex subagent's work leaves its thread's turn idle
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
70
                : cursor.parent ?? cursor.codexParent(among: cursors)

32
                : cursor.parent

102
a Codex subagent's responses count toward its thread's turn and keep it working while the thread waits
54
a Codex subagent misses its thread's log read after it
6
agents
59
Sources/Vorssaint/Services/AgentUsage/AgentUsageStore.swift
40
if codexParentSearch != cursors.count ||
27
if codexParentSearch < 0 ||
84
a Codex subagent read before its thread's log counts toward it once that log is read
45
a Codex subagent loses its thread's moved log
6
agents
59
Sources/Vorssaint/Services/AgentUsage/AgentUsageStore.swift
56
 || codexParentLog.map({ cursors[$0] == nil }) == true {
2
 {
60
a Codex subagent follows its thread's log when the log moves
49
a Codex child's copied running totals count again
6
agents
63
Sources/Vorssaint/Services/AgentUsage/Harness/CodexReader.swift
66
let key = "codex:\(state.codexTotalsSession):total:\(total.total)"
55
let key = "codex:\(state.session):total:\(total.total)"
72
a Codex child's copy of its parent's running totals is not counted again
60
a Codex subagent counts toward its reverted thread's old log
6
agents
59
Sources/Vorssaint/Services/AgentUsage/AgentUsageStore.swift
40
.max { $0.modified < $1.modified }?.path
40
.min { $0.modified < $1.modified }?.path
102
a Codex subagent's responses count toward its thread's turn and keep it working while the thread waits
37
Codex conversation starts its plugins
6
agents
60
Sources/Vorssaint/Services/AgentUsage/AgentCodexServer.swift
81
super.init(executable, arguments: ["-c", "features.plugins=false", "app-server"],
49
super.init(executable, arguments: ["app-server"],
57
a conversation starts Codex's server with its plugins off
48
a Claude mid-week reset moves the week's renewal
6
agents
63
Sources/Vorssaint/Services/AgentUsage/AgentClaudeAppUsage.swift
41
let confirmed = (agreed ?? newest).moment
27
let confirmed = last.moment
65
a reset used mid-week empties the week without moving its renewal
70
a confirmed Claude week outlives a renewal that went by without a drop
6
agents
63
Sources/Vorssaint/Services/AgentUsage/AgentClaudeAppUsage.swift
97
if !missed(confirmed, history: history, drops: drops, key: key, length: length, until: reading) {
9
if true {
97
a schedule whose renewal went by in plain sight without a drop has moved, so the last drop stands
67
a Claude week checks only the first renewal its old schedule places
6
agents
63
Sources/Vorssaint/Services/AgentUsage/AgentClaudeAppUsage.swift
23
while next <= reading {
20
if next <= reading {
95
a renewal seen going by without a drop moves the schedule even after an earlier one went unseen
48
Claude limits trade places with the Claude app's
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
108
if let latest = recent ?? [desktop, account].compactMap({ $0 }).max(by: { $0.observedAt < $1.observedAt }) {
98
if let latest = [desktop, account].compactMap({ $0 }).max(by: { $0.observedAt < $1.observedAt }) {
78
a recent account reading keeps its place when the Claude app saves a newer one
43
Claude Code's saved usage copy reads as new
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
99
if let fetched = saved.usageFetched, started.timeIntervalSince(fetched) > AgentClaudeServer.reuse {
85
if let fetched = saved.usageFetched, started.timeIntervalSince(fetched) > .infinity {
87
an answer from Claude Code's saved copy keeps its own time and an old copy is a failure
43
Claude Code's saved usage copy is dated now
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
85
AgentClaudeServer.limits(result, observed: min(Date(), saved.usageFetched ?? Date()))
50
AgentClaudeServer.limits(result, observed: Date())
87
an answer from Claude Code's saved copy keeps its own time and an old copy is a failure
50
Claude limits check lets Claude Code update itself
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
49
        environment["DISABLE_AUTOUPDATER"] = "1"

0

102
a check keeps the person's Claude Code opt-outs and proxy, never updates it and turns nothing else off
47
Claude limits check drops the person's opt-outs
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
61
            case let text as String: environment[key] = text

46
            case let text as String: _ = text

102
a check keeps the person's Claude Code opt-outs and proxy, never updates it and turns nothing else off
48
Claude limits asked every minute off the AI page
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
62
case nil: return pageVisible ? freshness : backgroundFreshness
26
case nil: return freshness
62
Claude Code is asked every minute only while the AI page shows
50
Claude limits retried soon after a settled failure
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
62
case .missing?, .needsSignIn?, .outdated?: return settledRetry
60
case .missing?, .needsSignIn?, .outdated?: return retryAfter
62
Claude Code is asked every minute only while the AI page shows
56
a Claude Code too old for get_usage reads as unreachable
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
90
if error.contains("supported") || error.contains("unknown") { return .failure(.outdated) }
94
if error.contains("not supported") || error.contains("unknown") { return .failure(.outdated) }
77
old CLIs, signed-out accounts and temporary failures retain distinct outcomes
42
Claude account percentages are not clamped
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
66
usedPercent: min(100, max(0, percent.doubleValue)), resetsAt: end)
48
usedPercent: percent.doubleValue, resetsAt: end)
77
account percentages outside 0 to 100 are clamped as the Claude app history is
36
an idle Claude session loses its row
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
77
guard resets == nil || end.map({ $0 > observed }) == true else { return nil }
60
guard end.map({ $0 > observed }) == true else { return nil }
91
an idle session without a renewal keeps its row for as long as the Claude app history would
49
a Claude limit read by another source warns again
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageSummary.swift
62
return resets.timeIntervalSince(was) > 60 && observedAt >= was
41
return resets.timeIntervalSince(was) > 60
57
the Claude app taking over a warned session warns no more
66
a reset used on a warned Claude week renews at the renewal it kept
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageSummary.swift
71
        if window.usedPercent + 1 < before.usedPercent { return true }

0

54
a reset used mid-week renews a warned week at the drop
58
Claude Code that never answers is asked every five minutes
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
100
case .unreachable?: return min(settledRetry, retryAfter * Double(1 << min(3, max(0, repeated - 1))))
37
case .unreachable?: return retryAfter
59
Claude Code that never answers is asked less and less often
45
Claude Code is asked while the Mac is offline
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
89
guard running, !paused, online, providers.contains(.claude), claudeAccountRequest == nil,
81
guard running, !paused, providers.contains(.claude), claudeAccountRequest == nil,
49
nothing asks Claude Code while the Mac is offline
58
Claude Code stays rarely asked once the Mac is back online
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
51
        if online { claudeAccountUnreachable = 0 }

0

32
back online the wait starts over
50
Claude Code is asked while nothing uses the limits
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
88
NotchAgentSupport.limitsInUse(pageShown: pageVisible || pageShows) else { return false }
26
true else { return false }
68
Claude Code is not asked while nothing shows or alerts on the limits
59
the page's Limits card waits for the page to count as shown
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageService.swift
48
limitsInUse(pageShown: pageVisible || pageShows)
35
limitsInUse(pageShown: pageVisible)
103
Claude Code is not asked while nothing shows or alerts on the limits, and the page's Limits card counts
62
Claude limits miss a session that began after the last reading
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentUsageSummary.swift
91

                || current.source == .account && began(window, after: previous.observedAt)
0

49
a session that began after the last reading warns
57
the resting island's AI limits do not count as using them
6
agents
56
Sources/Vorssaint/Services/Notch/NotchAgentSupport.swift
65
            || NotchSupport.idleContent(in: defaults) == .agents

0

102
limits are in use for their alerts, a live limit reading, the resting island or the page's Limits card
57
Claude Code installed with a version manager is not found
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
43
        folders += toolFolders(home: home)

0

65
Claude Code is found where version managers, Bun and pnpm keep it
55
Node versions sort by name when looking for Claude Code
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
60
.sorted { $1.version.lexicographicallyPrecedes($0.version) }
29
.sorted { $1.path < $0.path }
41
the newest Node's Claude Code comes first
61
a Claude Code on Node misses the Node a version manager keeps
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
57
([path] + toolFolders(home: home)).joined(separator: ":")
4
path
73
a Claude Code in ~/.claude/local runs on the Node a version manager keeps
66
Claude Code's PATH puts version managers before the system's tools
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
34
([path] + toolFolders(home: home))
34
(toolFolders(home: home) + [path])
99
a Claude Code in ~/.claude/local runs on the Node a version manager keeps, after the system's tools
66
Claude limits check drops the proxy the person set for Claude Code
6
agents
61
Sources/Vorssaint/Services/AgentUsage/AgentClaudeServer.swift
38
for key in optOuts + networkSettings {
20
for key in optOuts {
57
a check keeps the person's Claude Code opt-outs and proxy
55
Settings gives two Claude Code failures the same reason
6
agents
46
Sources/Vorssaint/Core/NotchAgentStrings.swift
41
case .outdated: return claudeCodeOutdated
44
case .outdated: return claudeCodeUnreachable
63
Settings says in every language why Claude Code could not check
51
Codex account checks ask Codex to renew the sign-in
6
agents
62
Sources/Vorssaint/Services/AgentUsage/CodexAccountLimits.swift
57
conversation.ask("account/read", ["refreshToken": false])
32
conversation.ask("account/read")
47
two Codex homes keep their own plans and limits
74
failed Codex account checks retry soon though only the person can fix them
6
agents
62
Sources/Vorssaint/Services/AgentUsage/CodexAccountLimits.swift
83
case .invalidProfile?, .missingCLI?, .needsSignIn?, .outdated?: return settledRetry
81
case .invalidProfile?, .missingCLI?, .needsSignIn?, .outdated?: return retryAfter
104
a Codex account is asked every five minutes, and after a failure only the person can fix every half hour
58
a renewal Codex already reported keeps asking every minute
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
94
reading.windows.contains { $0.resetsAt.map { $0 > reading.observedAt && $0 <= now } ?? false }
67
reading.windows.contains { $0.resetsAt.map { $0 <= now } ?? false }
74
a window that renews after the reading is asked about a minute later, once
47
closing the AI page kills a Codex account check
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
63
        visible = false
        syncTimer()
        let dropped
86
        visible = false
        cancelChecks()
        syncTimer()
        let dropped
91
closing the page lets a check under way finish, and opening it again does not start it over
48
a card refreshed during another check is ignored
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
49
guard isEnabled, visible || force else { return }
65
guard isEnabled, running == nil, visible || force else { return }
78
a card refreshed while another check runs shows it waiting and is checked next
48
the Settings preview starts Codex account checks
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
30
if !preview { visible = true }
14
visible = true
74
the Settings preview of the page shows account cards without checking them
50
the AI page runs an account timer without accounts
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
48
guard visible, isEnabled, !states.isEmpty else {
31
guard visible, isEnabled else {
56
the page runs no account timer when no account was added
46
a check the page asks for runs the login shell
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
86
let searching = next.asked && states[index].failure == .missingCLI && shellPath == nil
72
let searching = states[index].failure == .missingCLI && shellPath == nil
52
a check the page asks for never runs the login shell
43
renaming a Codex account restarts its check
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
109
guard var state = previous.first(where: { $0.id == profile.id && $0.profile.directory == profile.directory })
66
guard var state = previous.first(where: { $0.profile == profile })
61
renaming an account keeps its check under way and its reading
58
a Codex account check stopped by a lock is not asked again
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
111
            if let index = states.firstIndex(where: { $0.id == running.id }) { states[index].attempted = nil }

0

78
locking the Mac stops a check under way, and the page asks again when it shows
46
Codex account cards dim the default Codex card
6
agents
56
Sources/Vorssaint/Services/Notch/NotchAgentSupport.swift
66
return provider == .claude && age >= AgentClaudeAppUsage.freshness
43
return age >= AgentClaudeAppUsage.freshness
72
a default card dims only an old Claude reading, as before Codex accounts
48
Codex account folders travel in settings backups
6
agents
50
Sources/Vorssaint/Core/SettingsBackupSupport.swift
46
        DefaultsKey.notchAgentsCodexProfiles,

0

69
neither a settings export nor an import carries Codex account folders
56
Codex account checks run while the Limits card is hidden
6
agents
56
Sources/Vorssaint/Services/Notch/NotchAgentSupport.swift
88
providers(in: defaults).contains(.codex) && !hiddenCards(in: defaults).contains(.limits)
40
providers(in: defaults).contains(.codex)
66
with the Limits card hidden no account is checked, even when asked
49
removing a Codex account leaves its check running
6
agents
69
Sources/Vorssaint/Services/AgentUsage/CodexProfileLimitsService.swift
180
            if let running, !kept.contains(running.id) {
                running.cancellation.cancel()
                self.running = nil
                startNext()
            }

0

69
removing an account stops its check and leaves its late answer unused
51
a failed Codex account card shows its failure twice
6
agents
56
Sources/Vorssaint/Services/Notch/NotchAgentSupport.swift
76
guard hasWindows else { return (checking ? loading : failure ?? hint, nil) }
80
guard hasWindows else { return (checking ? loading : failure ?? hint, failure) }
73
a failed account card says so once, in place of its windows or under them
61
the Resets card names the default account without room for it
6
agents
56
Sources/Vorssaint/Services/Notch/NotchAgentSupport.swift
106
let base = row.contains { $0.accountID != nil || $0.namesDefaultAccount } ? accountCardHeight : cardHeight
80
let base = row.contains { $0.accountID != nil } ? accountCardHeight : cardHeight
67
the Resets card beside accounts makes room for the account it names
47
Codex account text speaks informally in Russian
6
agents
48
Sources/Vorssaint/Core/CodexAccountStrings.swift
50
chooseFolder: "Выберите папку Codex",
46
chooseFolder: "Выбери папку Codex",
49
Codex account text uses the formal register in ru
53
an engine plays the slider without the loudness curve
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
67
engine.gain = MixerRoutingSupport.gain(forVolume: latestApp.volume)
37
engine.gain = Float(latestApp.volume)
66
every engine plays an app's slider through the same loudness curve
50
saved app volumes are not moved onto the new curve
5
mixer
37
Sources/Vorssaint/Core/Defaults.swift
77
positions[id] = MixerRoutingSupport.volume(forGain: sanitizedAppVolume(gain))
40
positions[id] = sanitizedAppVolume(gain)
78
an app saved below 100% plays exactly as loud after the update, converted once
43
a microphone's non-finite gain is published
5
mixer
62
Sources/Vorssaint/Services/Audio/AudioInputDeviceManager.swift
53
return volume.isFinite ? min(max(volume, 0), 1) : nil
13
return volume
37
positive infinity main gain is hidden
60
panel Super key link shows the mapping without Accessibility
13
pointer-input
50
Sources/Vorssaint/UI/MenuPanel/MenuPanelView.swift
75
? (permissions.accessibility ? mappingLabel : superKeyStrings.manageButton)
14
? mappingLabel
76
the panel Super key row shows its mapping link only while the key is on with
53
panel Super key link shows the whole caption sentence
13
pointer-input
50
Sources/Vorssaint/UI/MenuPanel/MenuPanelView.swift
78
let mappingLabel = "\(superKeyStrings.sourceLabel(superKeySource)) \(keyCaps)"
34
let mappingLabel = modifierCaption
72
the panel Super key link reads the key and its key caps without the verb
52
the Power detail starts the peripheral battery reads
7
metrics
60
Sources/Vorssaint/Services/SystemMonitor/SystemMonitor.swift
89
|| (menuPanelNeeds.powerCard && defaults.bool(forKey: DefaultsKey.monitorPwrPeripherals))
85
|| (menuPanelNeeds.power && defaults.bool(forKey: DefaultsKey.monitorPwrPeripherals))
68
the Power and Battery time detail does not read peripheral batteries
58
an update lists peripheral batteries in Power for everyone
14
switcher-model
37
Sources/Vorssaint/Core/Defaults.swift
73
defaults.set(defaults.bool(forKey: DefaultsKey.menuBarPeripheralBattery),
18
defaults.set(true,
72
an update with the menu bar item off starts no peripheral reads in Power
54
a finished Bluetooth refresh waits for the next stride
5
notch
65
Sources/Vorssaint/Services/Metrics/PeripheralBatterySampler.swift
12
onRefresh?()
13
_ = onRefresh
46
a finished Bluetooth refresh asks for one read
46
a paused Bluetooth cache comes back as current
5
notch
65
Sources/Vorssaint/Services/Metrics/PeripheralBatterySampler.swift
75
if enabled, currentTime() - bluetoothObservedAt >= bluetoothCacheInterval {
10
if false {
76
a Bluetooth cache older than its refresh interval is not shown after a pause
52
the Power card stops asking for peripheral batteries
7
metrics
50
Sources/Vorssaint/UI/MenuPanel/MenuPanelView.swift
73
case .power: return SystemMonitorPanelNeeds(power: true, powerCard: true)
56
case .power: return SystemMonitorPanelNeeds(power: true)
70
the Power card reads peripheral batteries with the menu bar option off
48
the Power detail asks for the Power card's reads
7
metrics
53
Sources/Vorssaint/UI/MenuPanel/MetricDetailView.swift
43
return SystemMonitorPanelNeeds(power: true)
60
return SystemMonitorPanelNeeds(power: true, powerCard: true)
68
the Power and Battery time detail does not read peripheral batteries
23
browser covers start on
11
notch-music
37
Sources/Vorssaint/Core/Defaults.swift
47
        DefaultsKey.notchBrowserCovers: false,

46
        DefaultsKey.notchBrowserCovers: true,

55
browser covers stay off until their option is turned on
34
browser covers ignore their option
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
93
NotchSupport.isEnabled(in: defaults) && defaults.bool(forKey: DefaultsKey.notchBrowserCovers)
36
NotchSupport.isEnabled(in: defaults)
55
browser covers stay off until their option is turned on
55
a browser tab that starts with the song gives its cover
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
41
        if page == track { return true }

49
        if page.hasPrefix(track) { return true }

100
a short song title takes only the tab that names it whole, never one that starts with or mentions it
47
a browser tab reads as its newest history entry
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
89
let current = min(max((tab["index"] as? Int ?? entries.count) - 1, 0), entries.count - 1)
31
let current = entries.count - 1
91
each tab reads as the page it shows now, not its back history or the page it went back from
53
Apple is asked from a session saved before the lookup
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
49
        savedAt >= lookupStarted && tabs.contains
21
        tabs.contains
130
only YouTube tabs stay after reading, and only a session saved since the lookup began that shows YouTube Music lets Apple be asked
50
browser covers are looked up with their option off
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
101
        guard isEnabled(in: defaults),
              let bundle = playback.track.appBundleIdentifier,
62
        guard let bundle = playback.track.appBundleIdentifier,
55
browser covers stay off until their option is turned on
50
two songs that share a title share a browser cover
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
84
        return [bundle, playback.track.artist ?? "", title].joined(separator: "\n")

55
        return [bundle, title].joined(separator: "\n")

95
only a Firefox-family song is looked up, and two songs that share a title keep their own covers
40
a browser session of any size is decoded
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
72
        guard size > 0, size <= maximumSessionBytes else { return nil }

43
        guard size > 0 else { return nil }

62
a session that would decode past its size cap reads as nothing
35
Apple album art loads from any host
11
notch-music
65
Sources/Vorssaint/Services/Notch/NotchBrowserArtworkSupport.swift
94
              cover.host?.lowercased().hasSuffix(".mzstatic.com") == true else { return nil }

52
              cover.host != nil else { return nil }

73
album art loads only from Apple's image servers, whatever the reply names
51
an output level the labels show as 0% stays unmuted
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
77
                let mutes = MixerRoutingSupport.mutesOutput(atVolume: value)

39
                let mutes = value == 0

76
a coarse key step from a reading a hair above one step lands on 0% and mutes
52
the panel and command bar leave a zero level unmuted
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
86
        setOutputMuted(MixerRoutingSupport.mutesOutput(atVolume: level), for: device)

60
        if level > 0 { setOutputMuted(false, for: device) }

43
the command bar's volume 0 mutes the output
49
the reorder tooltip covers a row's controls again
5
mixer
49
Sources/Vorssaint/UI/MenuPanel/MixerSection.swift
75
                    }))
        }
    }

    private func updateArrangement
142
                    }))
                .help(FeatureStrings.mixer(l10n.language).arrange)
        }
    }

    private func updateArrangement
75
the mixer row does not replace its controls' tooltips with the reorder hint
35
the app icon loses its reorder hint
5
mixer
49
Sources/Vorssaint/UI/MenuPanel/MixerSection.swift
47

            .help(arrangementStrings.arrange)

1


54
the reorder hint remains on both the app icon and name
35
the app name loses its reorder hint
5
mixer
49
Sources/Vorssaint/UI/MenuPanel/MixerSection.swift
58
                        .help(arrangementStrings.arrange)

0

54
the reorder hint remains on both the app icon and name
74
quit protection forwards an extra-modifier confirmation to a remote screen
13
pointer-input
69
Sources/Vorssaint/Services/QuitProtection/QuitProtectionService.swift
43
confirmedWithExtraModifier: modifier != nil
33
confirmedWithExtraModifier: false
83
the confirmation tells the forwarding rule whether the extra modifier is still held
49
a refresh pass publishes the rows as it read them
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
56
        let next = applyingCurrentVolumes(to: readApps)

28
        let next = readApps

104
a refresh pass publishes and reconciles the current saved volumes, not the ones captured at request time
70
a row without a persistence key publishes the volume the pass captured
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
99
            row.volume = row.isBypassed ? 1 : (storedVolume(for: row.identity, saved: saved) ?? 1)

157
            row.volume = row.isBypassed ? 1
                : (row.persistenceID == nil ? row.volume : (storedVolume(for: row.identity, saved: saved) ?? 1))

112
a volume written while the pass read the HAL replaces the one captured at request time, and nothing else changes
62
hover hands focus between a window and its own suggestion list
13
pointer-input
75
Sources/Vorssaint/Services/FocusFollowsMouse/FocusFollowsMouseSupport.swift
40
            && !focusedWindowSharesRoot

1


77
hover keeps focus within a window and the suggestion list or popover it holds
49
hover never asks which window a pop-up hangs from
13
pointer-input
75
Sources/Vorssaint/Services/FocusFollowsMouse/FocusFollowsMouseService.swift
56
focusedWindowSharesRoot: target.focusedWindowSharesRoot,
31
focusedWindowSharesRoot: false,
94
hover asks the window server whether the hovered and focused windows hang from the same window
50
a pop-up's root stops at the overlay it hangs from
13
pointer-input
75
Sources/Vorssaint/Services/FocusFollowsMouse/FocusFollowsMouseSupport.swift
55
            root = parent
        }
        return root
73
            root = parent
            break
        }
        return root
83
child windows lead back to the window they hang from, through an overlay in between
45
an app's name keeps the .app the Finder shows
14
app-management
46
Sources/Vorssaint/Services/InstalledApps.swift
107
        var name = finderName
        if name.hasSuffix(".app") { name.removeLast(4) }
        return name

26
        return finderName

100
an app's name is shown without the .app the file manager adds while the Finder shows every extension
71
an app named from its bundle identifier keeps the .app the Finder shows
14
app-management
46
Sources/Vorssaint/Services/InstalledApps.swift
65
        return displayName(fromFinderName: finderName(url.path))

36
        return finderName(url.path)

61
an app is named from the file manager's name without its .app
63
an app routed during the silence opens a second AirPlay session
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
97
guard let pauseBegan, let rendererStartedAt, rendererStartedAt < pauseBegan else { return false }
42
guard let pauseBegan else { return false }
89
a renderer started during the silence, for an app routed meanwhile, is kept when it plays
50
AirPlay resumes on the renderer the speaker paused
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
57
        return now - pauseBegan >= Self.freshStreamAfter

21
        return false

82
a renderer that played through a pause of a few seconds is replaced by a fresh one
48
a gap between tracks restarts the AirPlay stream
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
41
now - pauseBegan >= Self.freshStreamAfter
21
now - pauseBegan >= 0
57
a gap shorter than the threshold keeps the stream running
42
the AirPlay stream never stops for silence
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
50
              remaining <= 0 else { return false }
49
              remaining < 0 else { return false }
53
after the delay of silence the running renderer stops
53
silence pauses an AirPlay stream that has no renderer
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
59
guard rendererStartedAt != nil,
              let remaining
19
guard let remaining
82
with no renderer running there is nothing to pause, and the next engine starts one
63
a renderer routed during the silence stops before its own delay
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
67
let quietSince = max(silentSince, rendererStartedAt ?? silentSince)
28
let quietSince = silentSince
86
a renderer started during the silence gets the whole delay before it stops for silence
67
the AirPlay backup check keeps waking up while the stream is paused
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
52
        rendererRunning && mixerActive && available

33
        mixerActive && available

82
the backup check stops while the stream is paused for silence and no renderer runs
59
an engine joining a paused AirPlay stream wakes the speaker
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
50
var startsRendererForNewStream: Bool { !isPaused }
45
var startsRendererForNewStream: Bool { true }
96
an engine that joins while the stream is paused starts no renderer and does not wake the speaker
58
the next sound after a pause for silence stays off AirPlay
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
85
        if isPaused {
            isPaused = false
            return true
        }

0

58
the next sound after a pause for silence starts a renderer
59
the AirPlay stream stays paused after its last stream ended
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
69
    mutating func lastStreamEnded() {
        isPaused = false
    }

44
    mutating func lastStreamEnded() {
    }

83
once the last stream ended nothing is paused, and the next engine starts a renderer
59
the AirPlay stream stops before the mixer reported anything
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
50
        guard let silentSince else { return nil }

48
        guard let silentSince else { return 0 }

57
nothing is stopped before the mixer has reported anything
52
AirPlay keeps counting silence after the mixer stops
5
mixer
58
Sources/Vorssaint/Services/Audio/AirPlayRouteManager.swift
68
    mutating func forgetSilence() {
        silentSince = nil
    }

42
    mutating func forgetSilence() {
    }

71
once the mixer stops, nothing is stopped until it reports silence again
53
an open but silent app keeps the AirPlay stream going
5
mixer
58
Sources/Vorssaint/Services/Audio/MixerRoutingSupport.swift
68
isPlaying && effectiveOutputDeviceUID.map(isAirPlaySentinel) == true
55
effectiveOutputDeviceUID.map(isAirPlaySentinel) == true
70
an app routed to AirPlay that is open but silent lets the stream pause
56
an app playing on the Mac keeps the AirPlay stream going
5
mixer
58
Sources/Vorssaint/Services/Audio/MixerRoutingSupport.swift
68
isPlaying && effectiveOutputDeviceUID.map(isAirPlaySentinel) == true
9
isPlaying
95
an app playing on the Mac lets the stream pause, even one set to AirPlay with no speaker picked
42
the mixer stops telling AirPlay what plays
5
mixer
53
Sources/Vorssaint/Services/Audio/AppVolumeMixer.swift
76
AirPlayRouteManager.shared.routedAudioChanged(active: apps.contains { app in
27
_ = (apps.contains { app in
92
every mixer reconcile tells AirPlay whether a routed app plays, only while AirPlay is listed
35
the gain slide starts at its target
5
mixer
50
Sources/Vorssaint/Services/Audio/MixerRender.swift
68
: renderSliding(source: source, into: output, from: start, to: gain)
67
: renderSliding(source: source, into: output, from: gain, to: gain)
59
a changed gain starts from the gain the last block ended on
49
the gain slide never moves on from its first gain
5
mixer
50
Sources/Vorssaint/Services/Audio/MixerRender.swift
39
if written > 0 { applied.value = gain }
56
if written > 0 { applied.value = applied.value ?? gain }
64
the block after a slide holds the new gain from its first sample
44
the channels of a slide share one vDSP start
5
mixer
50
Sources/Vorssaint/Services/Audio/MixerRender.swift
90
                channelStart = start
                vDSP_vrampmul(samples + sourceChannel
53
                vDSP_vrampmul(samples + sourceChannel
39
both sides of a sliding gain stay equal
45
a silent callback keeps the last audible gain
5
mixer
50
Sources/Vorssaint/Services/Audio/MixerRender.swift
57
        func reset() {
            value = nil
        }

24
        func reset() {}

54
muting during a missing tap keeps resumed audio silent
46
a gain that is not a number stays in the slide
5
mixer
50
Sources/Vorssaint/Services/Audio/MixerRender.swift
145
        guard gain.isFinite else {
            applied.value = nil
            return render(source: source, into: output, gain: gain)
        }

0

53
a gain that is not a number spoils only its own block
63
a script row's late answer closes a bar showing a row's actions
11
command-bar
61
Sources/Vorssaint/Services/CommandBar/CommandBarCatalog.swift
114
            guard case .search = service.mode,
                  service.activeCategory == categoryWhenActivated,

67
            guard service.activeCategory == categoryWhenActivated,

86
if the bar lists a row's actions while a script runs, its output is not copied over it
61
a script row's late answer closes a category opened meanwhile
11
command-bar
61
Sources/Vorssaint/Services/CommandBar/CommandBarCatalog.swift
67
                  service.activeCategory == categoryWhenActivated,

0

81
if the bar opens a category while a script runs, its output is not copied over it
68
a script row inside a category waits for an answer row it never gets
11
command-bar
61
Sources/Vorssaint/Services/CommandBar/CommandBarCatalog.swift
97
        guard service.activeCategory != nil
                || !CommandBarLinks.queryShowsAnswer(
48
        guard !CommandBarLinks.queryShowsAnswer(
87
inside a category, which never shows an answer row, the full name copies and closes too
60
a script's run never hands its answer to the row that ran it
11
command-bar
66
Sources/Vorssaint/Services/CommandBar/CommandBarScriptRunner.swift
38
                whenAnswered?(result)

0

82
a script run from part of its name runs once, copies its output and closes the bar
51
Return on a script already running drops its answer
11
command-bar
66
Sources/Vorssaint/Services/CommandBar/CommandBarScriptRunner.swift
127
        answerHandlers = whenAnswered.map { [cacheKey: $0] } ?? [:]
        guard !inFlight.contains(cacheKey) else { return }

127
        guard !inFlight.contains(cacheKey) else { return }
        answerHandlers = whenAnswered.map { [cacheKey: $0] } ?? [:]

85
Return while that same run is already going waits for it instead of losing its output
61
the first script to answer closes the bar over a later Return
11
command-bar
66
Sources/Vorssaint/Services/CommandBar/CommandBarScriptRunner.swift
59
answerHandlers = whenAnswered.map { [cacheKey: $0] } ?? [:]
63
if let whenAnswered { answerHandlers[cacheKey] = whenAnswered }
66
Return on another script while one runs copies the last one picked
74
a script still running closes the bar over a row that shows its own answer
11
command-bar
66
Sources/Vorssaint/Services/CommandBar/CommandBarScriptRunner.swift
59
answerHandlers = whenAnswered.map { [cacheKey: $0] } ?? [:]
65
if let whenAnswered { answerHandlers = [cacheKey: whenAnswered] }
80
Return on a row that shows its own answer takes over from a script still running
70
a mirroring display's brightness overlay looks only for its own screen
19
display-restoration
54
Sources/Vorssaint/Services/Display/BrightnessOSD.swift
78
return number == displayID || number == sharedScreenID || number == mirroredID
26
return number == displayID
82
a mirroring display's brightness overlay shows on the screen its mirror set shares
54
new wheel input keeps the previous pane's glide budget
13
pointer-input
52
Sources/Vorssaint/Services/SmoothScrollService.swift
61
|| glideFromContinuous != traits.isContinuous || retargeted {
47
|| glideFromContinuous != traits.isContinuous {
79
fresh input in another pane drops the old tail and fractional carry immediately
64
smooth scroll restarts its glide when the pointer drifts a point
13
pointer-input
52
Sources/Vorssaint/Services/SmoothScrollSupport.swift
94
|| hypot(input.point.x - target.point.x, input.point.y - target.point.y) > Self.driftTolerance
30
|| target.point != input.point
77
a pointer drifting a few points between ticks keeps the glide it is extending
42
the open switcher ignores Scroll Direction
14
switcher-model
57
Sources/Vorssaint/Services/Switcher/SwitcherSupport.swift
27
            event = turned

0

75
fractional wheel movement retains its remainder across pauses and inversion
67
the switcher stops passing Scroll Direction to its wheel navigation
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
73
selectionDelta(for: event, direction: directionApplies ? direction : nil)
26
selectionDelta(for: event)
66
the open switcher scrolls the way Scroll Direction turns the wheel
50
the directional window gesture reads the raw wheel
13
pointer-input
65
Sources/Vorssaint/Services/WindowLayout/WindowLayoutService.swift
72
let deltaY = wheel.getDoubleValueField(.scrollWheelEventPointDeltaAxis1)
72
let deltaY = event.getDoubleValueField(.scrollWheelEventPointDeltaAxis1)
80
the directional window gesture reads the wheel the way Scroll Direction turns it
45
smooth scroll glides a remote screen's scroll
13
pointer-input
52
Sources/Vorssaint/Services/SmoothScrollService.swift
145
        guard ScrollWheelHIDStage.shared.passed(event) else {
            return Unmanaged.passUnretained(event)
        }
        if AppSwitcher
22
        if AppSwitcher
84
a remote screen's scroll passes through raw and leaves the local glide on its window
53
the wheel tap turns and caps a remote screen's scroll
13
linear-scroll
47
Sources/Vorssaint/Services/ScrollInverter.swift
140
        guard ScrollWheelHIDStage.shared.passed(event) else {
            return Unmanaged.passUnretained(event)
        }
        // Smooth
17
        // Smooth
87
a remote screen's scroll is neither capped nor turned, and leaves the local carry alone
42
session taps turn a remote screen's scroll
13
linear-scroll
47
Sources/Vorssaint/Services/ScrollInverter.swift
56
              ScrollWheelHIDStage.shared.passed(event),

0

53
session taps read a remote screen's scroll as it came
48
the open switcher turns a remote screen's scroll
14
switcher-model
53
Sources/Vorssaint/Services/Switcher/AppSwitcher.swift
60
                && ScrollWheelHIDStage.shared.passed(event)

0

60
the open switcher leaves a remote screen's scroll as it came
50
wheel features go dead without the HID stage watch
13
pointer-input
51
Sources/Vorssaint/Services/ScrollWheelSupport.swift
46
        guard isWatching else { return true }

47
        guard isWatching else { return false }

59
with no HID tap watching, every wheel event counts as local
56
the HID stage compares an event's ticks with nanoseconds
13
pointer-input
51
Sources/Vorssaint/Services/ScrollWheelSupport.swift
95
timestamps[next] = EventTimestamp.nanoseconds(raw: raw, nowTicks: nowTicks, timebase: timebase)
22
timestamps[next] = raw
99
an event noted in mach ticks at the HID stage is found by the nanoseconds the annotated stage reads
55
the HID stage judges hardware wheels by their timestamp
13
pointer-input
51
Sources/Vorssaint/Services/ScrollWheelSupport.swift
56
        guard sourceProcessID != 0 else { return true }

0

61
a hardware event counts as local whatever its timestamp reads
65
smooth scroll cuts the glide of a pointer moving while it scrolls
13
pointer-input
52
Sources/Vorssaint/Services/SmoothScrollSupport.swift
39
static let driftTolerance: CGFloat = 24
38
static let driftTolerance: CGFloat = 8
76
a pointer still moving while the wheel turns keeps the glide it is extending
59
side-wheel shortcuts read the wheel before Scroll Direction
13
linear-scroll
72
Sources/Vorssaint/Services/MouseButtons/MouseButtonShortcutService.swift
63
        let wheel = ScrollInverter.directionApplied(to: event)

26
        let wheel = event

68
a side-wheel push reads the way horizontal Scroll Direction turns it
48
the HID stage ledger keeps only the newest event
13
pointer-input
51
Sources/Vorssaint/Services/ScrollWheelSupport.swift
33
next = (next + 1) % Self.capacity
8
next = 0
35
the HID stage ledger keeps the last
38
the HID stage is watched by a listener
13
pointer-input
52
Sources/Vorssaint/Services/ScrollWheelHIDStage.swift
20
options: .defaultTap
20
options: .listenOnly
45
the HID stage is watched by an active HID tap
42
the wheel tap stops watching the HID stage
13
pointer-input
47
Sources/Vorssaint/Services/ScrollInverter.swift
69
        ScrollWheelHIDStage.shared.setWatching(true, for: .wheelTap)

0

57
both wheel taps keep the HID stage watched while they run
70
Quit on close takes a minimize click for a close without Accessibility
14
app-management
52
Sources/Vorssaint/Services/WindowServerSupport.swift
67
return dx >= 0 && dy >= 0 && max(dx, dy) <= 35 && abs(dx - dy) <= 9
49
return dx >= 0 && dy >= 0 && dx <= 52 && dy <= 46
105
without Accessibility, a click on the minimize or zoom button is never taken for the close button (#3249)
75
Quit on close counts an unconfirmed traffic light click as a close anywhere
14
app-management
57
Sources/Vorssaint/Services/AutoQuit/AutoQuitService.swift
101
guard let element, let window = Self.topLevelWindow(from: element) else { return unconfirmedClose() }
96
guard let element, let window = Self.topLevelWindow(from: element) else { return candidate.pid }
101
a traffic light click Accessibility cannot confirm counts as a close only on the close button's place
48
Quit on close reads a minimized window as closed
14
app-management
57
Sources/Vorssaint/Services/AutoQuit/AutoQuitSupport.swift
80
            if windowIsMinimized(CGWindowID(windowID)) != false { return true }

0

95
a window minimized into the Dock keeps its app running when Accessibility cannot see it (#3249)
62
Extra Brightness covers the screen with one full screen window
14
app-management
63
Sources/Vorssaint/Services/Display/ExtraBrightnessSupport.swift
30
        return [lower, upper]

36
        return [lower.union(upper)]

64
no extra brightness overlay window reads as a full screen window
71
Extra Brightness rebuilds its own Space overlay on every desktop switch
14
app-management
63
Sources/Vorssaint/Services/Display/ExtraBrightnessSupport.swift
86
        sameDisplay && (inOwnSpace || (overlayOnActiveSpace && triggerOnActiveSpace))

97
        sameDisplay && ((inOwnSpace && false) || (overlayOnActiveSpace && triggerOnActiveSpace))

70
the overlay's own Space keeps the live windows across desktop switches
58
the opening island starts a further resize again from rest
5
notch
51
Sources/Vorssaint/Services/Notch/NotchSupport.swift
80
        var next = self
        next.width = width
        next.height = height

117
        var next = NotchMotionTimeline(from: self.size(at: time), to: size, begin: time)
        _ = (width, height)

68
the width keeps its speed, where starting again from rest stalled it
66
the island fits the Command Bar inside the pass that drew its rows
5
notch
51
Sources/Vorssaint/Services/Notch/NotchService.swift
39
        guard !waiting else { return }

105
        guard !waiting else { return }
        commandBarHeight = measured
        refreshPresentation()

99
the bar's measured height waits for the next turn of the main loop, not the pass that drew the rows
69
quit protection keeps native switcher ownership after a click ends it
15
quit-protection
69
Sources/Vorssaint/Services/QuitProtection/QuitProtectionService.swift
116
        // a click on one of its icons ends it with Command still held.
        nativeSwitcherSessionActive = false

72
        // a click on one of its icons ends it with Command still held.

72
an app activated while Command stays held ends native switcher ownership
43
saved GIFs are readable only by their owner
8
recorder
59
Sources/Vorssaint/Services/Recorder/RecorderGIFWriter.swift
85
        guard FileManager.default.createFile(atPath: url.path, contents: nil) else {

169
        guard FileManager.default.createFile(atPath: url.path, contents: nil,
                                            attributes: [.posixPermissions: 0o600]) else {

61
a saved GIF gets the same permissions as any other saved file
48
a backup carries app volumes as slider positions
5
mixer
50
Sources/Vorssaint/Core/SettingsBackupSupport.swift
48
        settings = exportedAppVolumes(settings)

0

73
a backup saves app volumes as the gains 3.4.1 plays, at the same loudness
