//! The "what's new" splash shown on the first launch after an update.
//!
//! The notes ship inside the binary rather than being fetched from the release
//! feed. A changelog that needs the network is a changelog that shows up blank
//! for anyone whose update landed while they were offline, and the text is
//! already written by the time the build runs.

use serde::Serialize;
use tauri::State;

use crate::state::AppState;

pub struct Release {
    pub version: &'static str,
    pub lines: &'static [&'static str],
}

/// Newest first. Add to the top when tagging a release; anything older than
/// the version a user last saw is skipped, so someone jumping three versions
/// gets all three.
pub const RELEASES: &[Release] = &[
    Release {
        version: "0.3.2",
        lines: &[
            "Fixes the region screenshot on more than one monitor, which 0.3.1 made worse: the overlay could open on one screen showing a frozen picture of another, so you were dragging over the wrong monitor's contents.",
            "The region picker now covers every screen at once. Drag across the gap between two monitors or stay on one - the choice is yours at the moment you take it, instead of a setting deciding beforehand.",
            "Underneath, the monitor layout is read the same way everywhere. Two different ways of numbering screens were in use, and where they disagreed one monitor's picture was placed at another's position.",
        ],
    },
    Release {
        version: "0.3.1",
        lines: &[
            "Screenshots can take every monitor at once, laid out as they sit on your desktop - Settings > Sharing. Recording is still one monitor; this changes screenshots and the region picker.",
            "The region picker now opens over the monitor it froze. It always opened on the primary one, so recording a second screen meant dragging over a picture of one monitor displayed on another, letterboxed and offset.",
            "Finding chat lines automatically is gone. It read a still frame well enough to look promising and a whole clip badly enough to be useless, and a redaction that sometimes misses is worse than none at all. The app is smaller for it.",
            "Hide chat no longer has to mean a black box in the corner for the whole clip. In the trimmer, scrub to where the chat needs covering, press \"Cover from here\", scrub to the end of it and press again. Mark as many stretches as you like; leave none and it covers the whole clip exactly as before.",
            "The tall dark bar that appeared down the middle of the screen during a region screenshot - and in anything recorded while one was open - is gone. Two elements shared an id, so one of them was being stretched from the top of the screen to the bottom.",
        ],
    },
    Release {
        version: "0.3.0",
        lines: &[
            "Hide individual chat lines instead of blacking out the whole corner of the picture. Name the channels you care about in Settings - Faction, Admin, OOC - and the trimmer will find just those lines in a clip and cover each one only while it is on screen.",
            "It reads the lines rather than going by colour, because colour cannot tell channels apart: every faction picks its own, so two faction lines can be green and blue while an unrelated channel matches either.",
            "Nothing is covered on a guess. The trimmer lists what it read, draws each box over the video at the moment it appears, and lets you strike out anything it got wrong before you save.",
            "It takes about a second per half-second of clip and shows how far along it is. A line that wraps onto a second line is covered too; a /me directly underneath a matched line may be covered as well, which is why the list is there.",
        ],
    },
    Release {
        version: "0.2.20",
        lines: &[
            "The app no longer goes \"Not responding\" while a session is being saved. Closing the game stops the recording and stitches it together, which on a long session takes a minute - and the window froze for all of it. It was never a crash; the status check ran on the same thread and waited for the save to finish.",
            "It now says what it is doing while it does it: a banner saying the session is being saved, visible from every page.",
        ],
    },
    Release {
        version: "0.2.19",
        lines: &[
            "Two hotkeys could end up on the same combination, and the second one then did nothing. 0.2.17 moved a saved F9 onto Ctrl+F9 without noticing that Toggle buffer was already there. Anything overlapping is separated on the next start, and the app says what it moved.",
            "A trim no longer looks hung at the end. Every frame is encoded at 100%, but ffmpeg still has to move the index to the front of the file, which on a long clip is a wait of its own - it says \"Finishing the file…\" instead of sitting on 100%.",
            "Trimming is written to the log: what was asked for, which encoder was used, how long ffmpeg took, and how long it took to put the result in place. None of it was recorded before, so a trim that stopped part way through left nothing to look at.",
            "ffmpeg stopping with nothing to say is reported as having been killed, rather than as \"failed without saying why\".",
            "Installing an update writes about ten lines to the log instead of about 1,450. One download was enough to push an evening of recording out of the history that was meant to survive it.",
        ],
    },
    Release {
        version: "0.2.18",
        lines: &[
            "Trimming shows a progress bar and how long is left. It used to say \"Trimming…\" and go on saying it - for minutes, on a long session - with no way to tell a slow encode from a hung one. The numbers come from ffmpeg itself, so they stay honest when it slows down.",
            "The trimmer will save again. Save was greyed out until you had trimmed something, which meant blacking out the chat across a whole clip - the commonest reason to open it - was refused outright. That re-encodes every frame, so it is real work and is allowed now.",
            "When Save is unavailable it says why, instead of being grey for no stated reason.",
            "Fast trim no longer comes back to life mid-drag. Turning on Hide chat disabled it correctly and the next nudge of a handle silently re-enabled it, offering the one combination the app refuses.",
        ],
    },
    Release {
        version: "0.2.17",
        lines: &[
            "If ffmpeg cannot run, the app says which ffmpeg.exe it picked and why Windows will not start it, instead of passing on \"%1 is not a valid Win32 application\". That message named neither the file nor which of the three places it had been found in.",
            "Every log now opens with the ffmpeg it chose and the version that binary reports - or that it cannot be run, or that none was found at all. The path had never been written down anywhere, so there was no way to answer \"which ffmpeg?\" after the fact.",
        ],
    },
    Release {
        version: "0.2.16",
        lines: &[
            "The trimmer's buttons work. The video was overflowing the area it sat in and painting over the row beneath it, so \"Play selection\", \"Start here\" and \"End here\" could be seen, could be hovered, and did nothing at all - at every window size.",
            "Hotkeys have moved off the keys FiveM needs. F8 is the console: a Windows hotkey is not shared with the game, so F8 opened the console and then would not close it. Your bindings are moved to the same key with Ctrl added - F8 becomes Ctrl+F8 - and the app tells you when it does. Settings warns if you pick one of them back.",
            "The trimmer now shows the chat blackout over the video, so you can see what it will cover before you trim rather than after.",
            "If no chat region has been set, the trimmer says so instead of hiding the option. It used to disappear entirely, which was impossible to tell apart from the feature not working.",
            "A recording whose length was never written - a session interrupted part way through saving - now opens in the trimmer instead of refusing with \"could not read how long that clip is\".",
            "Clips and sessions are assembled beside their destination and moved into place only when they are finished. A crash or a forced quit part way through used to leave the half-written file sitting in the library, looking like a recording that had gone wrong. Any left over from earlier runs are cleared at startup.",
        ],
    },
    Release {
        version: "0.2.15",
        lines: &[
            "Changing a setting while a session is recording no longer restarts the encoder. It used to, and a session is stitched together from its segments without re-encoding - so changing the encoder, resolution, frame rate or bitrate part way through produced a recording that plays up to that moment and is broken after it. The new settings are kept and take effect when the session ends.",
            "A session whose segments stop matching part way through - usually the audio device being lost - now says so in the log and when it is saved, instead of quietly writing a broken file.",
            "Recording says what it is doing in the log at last: when the encoder starts and with what, when a session starts and stops, how many segments it had, and how long stitching took. Nothing about recording was written down before, which is why the logs from a whole day of this said nothing about it.",
            "Installing an update is no longer reported as a crash the next time the app starts.",
        ],
    },
    Release {
        version: "0.2.14",
        lines: &[
            "Fixes region capture, which 0.2.12 broke: every capture sat for a second and a half before the overlay appeared. The overlay was being built hidden so it could be shown only once it had painted, and a hidden window does not run its page at all, so it never got the chance to say it had.",
            "The white flash is dealt with a different way now - the overlay window is given a dark background of its own, and the page keeps the previous capture hidden until the new one has decoded.",
            "A version of its own rather than a second 0.2.13, since one of those was already built and installed without this fix in it.",
        ],
    },
    Release {
        version: "0.2.13",
        lines: &[
            "Logs now survive restarts. The last five runs are kept as fivemclip.log.1 to .5, because only one was kept before - and installing an update restarts the app twice, which was enough to lose the log of the crash you were trying to diagnose.",
            "Every log now opens by saying whether the previous run shut down cleanly or died, so \"did it crash?\" is answered on the first line rather than worked out.",
            "It also records which encoder, monitor and bitrate were in use. A crash that leaves no error behind is usually a driver or a GPU encoder, and that line is the first clue. No webhooks or keys are ever written to it.",
        ],
    },
    Release {
        version: "0.2.12",
        lines: &[
            "Region capture works again after the first one. Every capture but the first opened onto \"The captured frame is missing\" - the screen was only being frozen on the path that built the overlay, and the capture before it had deleted the frame. Broken since 0.2.7; sorry.",
            "No more white flash. The overlay is built hidden and only shown once the frozen screen is actually painted onto it, so it no longer appears white over the game and fill in afterwards.",
            "This panel now fits the window. Catching up on three releases at once made it taller than the app, and the top of it could not be scrolled to at all - so it began above the top edge and the button was below the bottom one.",
            "The heading and the button stay put now while the notes scroll between them, at every window size down to the smallest the app allows.",
            "The first-run screen had the same fault, where it would have meant not being able to reach Get started.",
        ],
    },
    Release {
        version: "0.2.11",
        lines: &[
            "Upload clips to your own cloud storage, with no Discord size limit in the way. Settings \u{2192} Your own cloud storage.",
            "It is your bucket, not ours: your storage, your bill, your keys. Cloudflare R2 is the one to use - it charges nothing to serve what you upload, which is where the cost of sharing clips actually is. Pennies a month for a folder of clips.",
            "Works with anything S3-compatible. A \"To cloud\" button appears on every clip and screenshot once it is set up, and copies the link when it is done.",
        ],
    },
    Release {
        version: "0.2.10",
        lines: &[
            "A Check for updates button in Settings, which tells you what it found - including when you are already up to date, when GitHub could not be reached, and when a copy cannot update itself at all.",
            "The update banner now shows whatever tab you are on. It was inside the Record view, so it was invisible from Library and Settings.",
            "Between them, that was the whole of \"update checking does not work\": four different outcomes all showed nothing, on a tab you were probably not looking at.",
        ],
    },
    Release {
        version: "0.2.9",
        lines: &[
            "Black out the chat box in trimmed clips, for servers whose rules do not allow showing staff chat, reports or OOC. Settings \u{2192} Hiding the chat, then drag over the chat box while it has something in it.",
            "Filled solid, not blurred. A blur over moving footage can be averaged back out across frames, so a blurred clip is not the same as a clean one.",
            "It needs a re-encode, so it cannot be combined with a fast trim - the Fast button says so rather than quietly handing back a clip that still shows the chat.",
        ],
    },
    Release {
        version: "0.2.8",
        lines: &[
            "More than one Discord channel. Name them - Clips, Staff, whatever - and pick where each thing goes when you send it.",
            "Each channel keeps its own upload limit, because two servers can have two different boost levels and one number for both means refused uploads.",
            "A channel is only offered for files it would actually accept, and the trimmer squeezes to whichever channel you picked. The webhook you already had is carried over as your first channel.",
        ],
    },
    Release {
        version: "0.2.7",
        lines: &[
            "The region overlay is reused rather than rebuilt for every capture. Building a fullscreen window each time raced with the previous one closing, and it is the leading suspect for a crash after a long evening of captures.",
            "A region capture could show you the screen as it was last time. The frozen frame is always written to the same file and the overlay only ever loaded it once.",
            "The log now says when the app shut down cleanly, so a log that simply stops can be told apart from one that ends.",
        ],
    },
    Release {
        version: "0.2.6",
        lines: &[
            "FiveMClip can record your whole session: it starts when the game launches and saves when it closes, so an evening is on disk rather than only the moments you pressed a key for.",
            "Off by default, in Settings under Behaviour. It is large - the setting tells you how many gigabytes an hour at your current bitrate.",
            "A game that crashes saves the session rather than losing it, because from here a crash looks the same as closing.",
        ],
    },
    Release {
        version: "0.2.5",
        lines: &[
            "Settings apply as you change them. The Save settings button is gone, and so is changing something, walking away and finding it never took.",
        ],
    },
    Release {
        version: "0.2.4",
        lines: &[
            "Saving a clip from the tray menu respects your clip length. It was still writing the whole buffer - the hotkey and the button were fixed when the two settings were split apart, and this third way in was missed.",
            "The log names its threads and times the screen grab behind a region capture, so a slow or flashing capture says which part was slow.",
        ],
    },
    Release {
        version: "0.2.3",
        lines: &[
            "Send a clip or screenshot straight to Discord. Paste a webhook URL in Settings and pick the upload limit your server actually allows.",
            "Clips are almost always too big for Discord, so the trimmer squeezes rather than cuts: pick the moment you want and Fit & send works out the bitrate that fits it under the limit.",
            "It says what that will cost before you commit, and refuses outright when a clip is long enough that fitting it would only produce a smear.",
        ],
    },
    Release {
        version: "0.2.2",
        lines: &[
            "Taking a screenshot no longer freezes the game for about a second. It was asking the capture source for one frame per second, so it sat waiting out the whole interval before it got one.",
            "Opening FiveMClip twice now raises the copy you already have instead of starting a second one. Two copies shared a buffer folder and wrote over each other's footage.",
            "Updates are rechecked while the app is running, not only when it starts - useful if you leave it in the tray for weeks.",
            "New installs start with Windows by default, ticked on the first-run screen with the reason. A replay buffer only helps if it was already running. Anyone who turned it off stays off.",
            "How long a screen grab took is now in the log, so if your machine still hitches there is a number rather than a guess.",
        ],
    },
    Release {
        version: "0.2.0",
        lines: &[
            "Mark a moment while you record. Press F7 during a session and the Library and the trimmer both remember where it was.",
            "The trim timeline shows every mark as a tick you can click to jump to, with buttons to step between them.",
            "A three hour session is no longer something you have to scrub through to find the one thing you kept it for.",
        ],
    },
    Release {
        version: "0.1.9",
        lines: &[
            "Clip length is its own setting. A clip used to be the whole buffer, so a 20 minute buffer wrote a 20 minute file every single time you pressed the key. Keep a long buffer and a short clip.",
            "Library cards have a Folder button that shows the file in Explorer.",
            "The Record tab shows all five hotkeys, including the session and buffer ones it had been leaving out.",
        ],
    },
    Release {
        version: "0.1.8",
        lines: &[
            "Print Screen can be used as a hotkey. Windows swallows that key on the way down, so the settings box never saw it being pressed at all.",
            "If Windows is holding Print Screen for the Snipping Tool, the app now says so and points at the setting instead of blaming another program.",
        ],
    },
    Release {
        version: "0.1.7",
        lines: &[
            "Rebinding a hotkey works. Numpad keys, Space and anything with Shift were saved in a form the app could not register, so those bindings silently never fired - function keys and plain letters were fine, which is what made it look like it worked.",
            "Sessions save as MP4 instead of MKV, so Windows will preview them and anywhere you upload them will take them. Sessions you already have keep working.",
            "Library cards say whether they are a clip, a session or a screenshot - three recordings of the same scene were three identical thumbnails.",
        ],
    },
    Release {
        version: "0.1.6",
        lines: &[
            "Clips and sessions can be trimmed: Trim in the Library, drag the two handles, save.",
            "Save re-encodes so the part you cut is genuinely gone. Fast trim is instant but leaves up to two seconds of it inside the file - use it for tidying a highlight, not for cutting something out.",
            "The Library refreshes itself after an edit or a trim instead of showing the old thumbnail until you press Refresh.",
        ],
    },
    Release {
        version: "0.1.5",
        lines: &[
            "The screenshot editor can mark things up as well as hide them: Arrow, Box and Crop, alongside the redaction tools.",
            "Arrows and boxes are drawn with a dark outline, so one colour stays readable on a night street and on a blown-out minimap.",
            "Crop is undoable like everything else - it is applied when you save, not when you drag it.",
        ],
    },
    Release {
        version: "0.1.4",
        lines: &[
            "Screenshots remember their ImgBB link - upload once, copy it again any time from the Library.",
            "The disk space sliders finally show their value, so \"stop recording when free space drops below\" says below what.",
            "This screen: after an update, a short note on what changed.",
        ],
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct WhatsNew {
    pub version: String,
    pub releases: Vec<ReleaseNotes>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseNotes {
    pub version: String,
    pub lines: Vec<String>,
}

/// Sort key for a version string, ignoring any `-dev.x` suffix so a local
/// build compares equal to the release it was cut from.
fn ordinal(version: &str) -> (u32, u32, u32) {
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Notes the user has not seen yet, or `None` if there is nothing to show.
#[tauri::command]
pub fn whats_new(state: State<AppState>) -> Option<WhatsNew> {
    let current = env!("CARGO_PKG_VERSION");
    let (last_seen, setup_complete) = {
        let s = state.settings.lock();
        (s.last_seen_version.clone(), s.setup_complete)
    };

    if last_seen == current {
        return None;
    }

    let releases: Vec<ReleaseNotes> = if last_seen.is_empty() {
        if !setup_complete {
            // A fresh install. First-run setup is the introduction; a list of
            // changes to software they have never run means nothing.
            return None;
        }
        // Upgraded from a version that predates this field, so there is no way
        // to know what they last ran. Show the release they just landed on.
        RELEASES
            .iter()
            .filter(|r| ordinal(r.version) == ordinal(current))
            .map(notes)
            .collect()
    } else {
        let floor = ordinal(&last_seen);
        RELEASES
            .iter()
            .filter(|r| ordinal(r.version) > floor)
            .map(notes)
            .collect()
    };

    if releases.is_empty() {
        return None;
    }
    Some(WhatsNew {
        version: current.to_string(),
        releases,
    })
}

fn notes(r: &Release) -> ReleaseNotes {
    ReleaseNotes {
        version: r.version.to_string(),
        lines: r.lines.iter().map(|l| l.to_string()).collect(),
    }
}

/// Remember that these notes have been read.
#[tauri::command]
pub fn dismiss_whats_new(state: State<AppState>) -> Result<(), String> {
    state.settings.lock().last_seen_version = env!("CARGO_PKG_VERSION").to_string();
    state.persist()
}

/// The notes for a version that has already shipped must not change.
///
/// Twice now, work has landed on top of an unreleased version number that got
/// tagged in between - so the entry for a release already on people's machines
/// grew lines describing fixes that build does not contain. The what's-new
/// panel is the one place the app explains itself, and a panel claiming a fix
/// that is not there is worse than one that says nothing.
///
/// Compared against what each tag actually shipped, which is the only source of
/// truth for it. Skips where git or the tags are not available rather than
/// failing, since a shallow CI checkout has neither.
#[cfg(test)]
mod shipped_notes_are_immutable {
    use super::RELEASES;

    fn at_tag(version: &str) -> Option<String> {
        let out = std::process::Command::new("git")
            .args(["show", &format!("v{version}:src-tauri/src/whatsnew.rs")])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// The `lines` of one release, as they appear in a copy of this file.
    fn lines_in(source: &str, version: &str) -> Option<Vec<String>> {
        let start = source.find(&format!("version: \"{version}\""))?;
        let rest = &source[start..];
        let end = rest.find("\n    },")?;
        Some(
            rest[..end]
                .lines()
                .map(str::trim)
                .filter(|l| l.starts_with('"'))
                .map(str::to_string)
                .collect(),
        )
    }

    #[test]
    fn a_release_that_is_already_out_still_says_what_it_said() {
        let here = include_str!("whatsnew.rs");
        let mut checked = 0;

        for release in RELEASES {
            let Some(shipped) = at_tag(release.version) else {
                continue; // never tagged, or no git history here
            };
            let Some(was) = lines_in(&shipped, release.version) else {
                continue; // predates this file's shape
            };
            let now = lines_in(here, release.version).unwrap_or_default();
            assert_eq!(
                was, now,
                "the notes for {} have changed since it was released - if this is new \
                 work, it belongs in a new version, not in one already installed",
                release.version,
            );
            checked += 1;
        }

        eprintln!("checked {checked} released version(s) against their tags");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_builds_compare_equal_to_their_release() {
        assert_eq!(ordinal("0.1.4"), ordinal("0.1.4-dev.36.abc1234"));
    }

    #[test]
    fn ordering_is_numeric_not_lexical() {
        assert!(ordinal("0.1.10") > ordinal("0.1.9"));
    }

    #[test]
    fn every_release_is_listed_newest_first() {
        for pair in RELEASES.windows(2) {
            assert!(
                ordinal(pair[0].version) > ordinal(pair[1].version),
                "{} should sort above {}",
                pair[0].version,
                pair[1].version
            );
        }
    }

    /// The splash is useless if the version being shipped has no entry.
    #[test]
    fn the_current_version_has_notes() {
        let current = ordinal(env!("CARGO_PKG_VERSION"));
        assert!(
            RELEASES.iter().any(|r| ordinal(r.version) == current),
            "add a whatsnew::RELEASES entry for {}",
            env!("CARGO_PKG_VERSION")
        );
    }
}
