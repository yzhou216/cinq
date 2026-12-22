// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The [`Message`] enum itself

use std::{ffi::OsString, net::IpAddr, path::PathBuf};

use iced::{mouse, window};

use super::{Direction, Focus, Fold, Height, LineKey, Page, Report, Setting, Tab};
use crate::{
    back::{CueId, Device, Edit, Kind, OutputId, PatchEdit, Place, Remote},
    front::{
        keymap::{Action, Press},
        update::Read,
    },
};

/// Operator intent or a report of work done, which becomes a back-end
/// command or an interface change.  While the outputs show in place of the
/// cue list, the messages that add, move, copy, cut, paste, delete, undo,
/// and redo act on outputs where their documentation names cues.
#[derive(Debug, Clone)]
pub enum Message {
    /// Fires the standby cue of the list in view along with its chain
    Go,
    /// Fades out every playing cue and stops the rest, closes the help page,
    /// and gives up the search line
    Panic,
    /// Drops the keys typed so far, gives up the search line, and leaves a
    /// field, without touching playback
    Cancel,
    /// Pauses every running cue
    PauseAll,
    /// Resumes every running cue that is paused
    ResumeAll,
    /// Stops one running cue, as its Stop button in the sidebar does
    Stop(CueId),
    /// Selects a cue, as a click on its row does
    Select(CueId),
    /// Moves the selection by a number of cues, downwards when positive
    Step(isize),
    /// Selects the row counted from one, or the last cue past the end
    Row(usize),
    /// Scrolls the list by a page and moves the selection with it.  The
    /// count typed before the keys sets the rows of a half page and counts
    /// the whole pages.
    Page(Page, Option<usize>),
    /// The wheel of the mouse turned over the main window, which may have
    /// scrolled the rows
    Wheeled,
    /// Scrolls the list a number of rows, down when positive, and keeps the
    /// selection in view
    Scroll(isize),
    /// Selects the row at a height in view as a jump, counted from the top
    /// or the bottom with the count typed before the keys
    InView(Height, Option<usize>),
    /// Scrolls the list to put the selected row at a height in view, after
    /// selecting the row that the count typed before the keys names
    Place(Height, Option<usize>),
    /// Collapses or expands groups of the cue list
    Fold(Fold),
    /// Collapses the group, or expands it where it is collapsed, as a click
    /// on its mark does
    FlipGroup(CueId),
    /// Drop-down menu opened, when true, or closed
    MenuOpen(bool),
    /// The highlight of the open menu of the Device list of an output moved
    /// onto its default option, or off it, or the menu closed, which tells
    /// that no option has it
    DefaultHighlighted(bool),
    /// Moves standby to the selected cue
    StandbySelected,
    /// Shows the cue list at an index, counted from zero, as a click on it in
    /// the sidebar does
    SwitchList(usize),
    /// Shows the cue list a number of places down the sidebar, or up when
    /// negative, where the outputs follow the last list, stopping at either end
    StepList(isize),
    /// Goes a number of places back, among those that jumps have left
    Back(usize),
    /// Goes a number of places forward, among those that going back has passed
    Forward(usize),
    /// Opens the search line, which selects the rows that its text matches,
    /// searching up the list when `Backward`
    Search(Direction),
    /// Text of the search line as typed, which selects the first row from where
    /// the search began that matches it
    Searching(String),
    /// Recalls a search into the search line with a key of Vim's command
    /// line
    SearchKey(LineKey),
    /// Accepts the text of the search line, as Enter does in it, for the keys
    /// of the next and previous match
    SearchAccepted,
    /// Selects the row a number of matches of the last search further on in
    /// the direction that it went, or the other way when negative
    SearchStep(isize),
    /// Locks editing for a performance when true, or unlocks it
    ShowMode(bool),
    /// Shows a tab of the inspector, as a click on it does
    Tab(Tab),
    /// Shows the tab of the inspector a number of places to the right, or to
    /// the left when negative, wrapping around at either end
    StepTab(isize),
    /// Shows the tab of the inspector with a number, counted from one, or the
    /// last tab when there are fewer
    ShowTab(usize),
    /// Sets the kind of the cues that [`Self::Add`] makes, as a pick in the
    /// New cue list of the toolbar does
    NewKind(Kind),
    /// Adds a number of cues in a row next to the selection, on the side that
    /// the function picks, as one change
    Add(fn(CueId) -> Place, usize),
    /// Moves the selected cue by a number of places, downwards when
    /// positive
    Move(isize),
    /// Moves a number of cues from the selection down into the group above
    /// them, with the cues that they hold
    Indent(usize),
    /// Moves a number of cues from the selection down out of their groups,
    /// with the cues that they hold
    Outdent(usize),
    /// Copies a number of cues from the selection down to the clipboard
    Copy(usize),
    /// Copies a number of cues from the selection down to the clipboard and
    /// deletes them
    Cut(usize),
    /// Pastes the clipboard a number of times next to the selection, on the
    /// side that the function picks
    Paste(fn(CueId) -> Place, usize),
    /// Deletes a number of cues from the selection down
    Delete(usize),
    /// Applies the operator `Cut`, `Copy`, `Delete`, `Indent`, or `Outdent`
    /// to the cues from the selection to where the motion `Next`,
    /// `Previous`, `First`, or `Last` would move it, counted as the motion
    /// is
    Across(Action, Action, Option<usize>),
    /// Changes a setting of a cue, as a field of the inspector does
    Edit(CueId, Edit),
    /// Adds an instrument to the light patch, or removes one or changes its
    /// name or address
    Patch(PatchEdit),
    /// Asks which file an audio, video, or picture cue plays or shows
    ChooseFile(CueId),
    /// Answers [`Self::ChooseFile`] with the file for the cue of the show
    /// with that serial number, which a show opened since does not take
    FileChosen(u64, CueId, PathBuf),
    /// Tells that the chooser of [`Self::ChooseFile`] closed, with a file or not
    ChooserClosed,
    /// Undoes a number of changes, stopping at the oldest
    Undo(usize),
    /// Redoes a number of changes, stopping at the newest
    Redo(usize),
    /// Moves the keyboard to a text field, or back to the cue list
    Focus(Focus),
    /// Labels every place that a click acts on, or takes the labels away if
    /// they are there
    Hint,
    /// Nothing, which the keys of a menu amount to outside one
    Nothing,
    /// Opens the help page, or closes it where it is open
    ToggleHelp,
    /// Closes the help page
    CloseHelp,
    /// Key that no widget kept, whether typed outside any text field or one
    /// that acts in fields, or a key of GO or Panic that a field took
    /// without typing it, and whether it is a repeat of a key held down
    Typed { press: Press, repeat: bool },
    /// Command that arrived over OSC from a host, which acts as a click
    /// that leaves hint mode
    Remote(IpAddr, Remote),
    /// Opens a web page or a file in the program that the desktop opens it
    /// with
    OpenLink(OsString),
    /// Opens the configuration file in the program that the desktop opens
    /// it with, making it first when it is not there yet
    EditConfig(PathBuf),
    /// Opens the tutorial in the program that the desktop opens PDF files
    /// with
    OpenTutorial,
    /// Asks for the audio devices afresh, as their list opens
    ListAudioDevices,
    /// Plays the sound on the audio device of an ID, or on the default
    /// device without one, and keeps the choice in the configuration file
    ChooseAudioDevice(Option<String>),
    /// Shows the outputs of the show in place of a cue list
    ShowOutputs,
    /// Shows the outputs and selects one of them, as a warning about it does
    InspectOutput(OutputId),
    /// Selects an output, which the inspector then shows
    SelectOutput(OutputId),
    /// Text typed into the field of a setting, which applies once it reads
    /// as a value, or once the field is left for a level or channels
    SettingTyped(Setting, String),
    /// Puts an output on an audio device, as a pick in its Device list does
    OutputDevice(OutputId, Device),
    /// Asks which show file to open
    Open,
    /// Show read from its file, with the unsaved changes kept for it
    Opened(Box<Read>),
    /// Saves the show in its file, or asks where to save a show that has
    /// none
    Save,
    /// Asks where to save the show, and saves it there
    SaveAs,
    /// Saves the show in a file that the chooser picked, which becomes its file
    /// once written
    SaveTo(PathBuf),
    /// Mouse button pressed anywhere in a window
    Clicked,
    /// Mouse button pressed inside the field of a setting, which comes before
    /// the [`Self::Clicked`] of the same press
    ClickedIn(Setting),
    /// Back or forward button of the mouse pressed in a window
    SidePressed(window::Id, mouse::Button),
    /// Switches the stage window into fullscreen or out of it, or brings it
    /// back where the operator closed it and the show holds a video or picture
    /// cue
    ToggleFullscreen,
    /// Window closed, which ends cinq where it is the main window
    Closed(window::Id),
    /// Report of something that happened without the operator
    Report(Report),
}
