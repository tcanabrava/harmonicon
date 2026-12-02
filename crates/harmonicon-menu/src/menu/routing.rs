// SPDX-License-Identifier: MIT

//! The menu's own sub-state ([`MenuPage`]) and the systems that route
//! between pages: `route_menu_entry` (deciding which page `AppState::Menu`
//! lands on), `check_loading` (the `SongLoading` → `Playing` gate), and
//! `handle_menu_escape` (Back-navigation on Esc).

use bevy::prelude::*;

use harmonicon_app::app::{
    AppState, GameplayMode, ReturnToHelpAbout, ReturnToOptions, ReturnToPlay, ReturnToSongList,
    SelectedSong,
};
use harmonicon_platform::settings::MyInstruments;

use super::pages::tutorial;

// ── Menu sub-states (only active while AppState == Menu) ──────────────────────

/// `Reflect` for the same reason as [`AppState`] — see its doc comment.
#[derive(SubStates, Default, Debug, Clone, PartialEq, Eq, Hash, Reflect)]
#[source(AppState = AppState::Menu)]
pub enum MenuPage {
    #[default]
    Main,
    /// The full app's instrument grid, opened on launch and from the main menu.
    InstrumentSelect,
    /// First-launch greeting: point the player at microphone setup, the
    /// guided tour, and a first lesson, instead of dropping them on `Main`
    /// with no indication that this game needs a working mic. Reached only
    /// via `harmonicon_app::profile::FirstRun`, never from another page.
    Welcome,
    Play,
    ArtistList,
    /// "Which harmonica are you holding?" — between picking a song and
    /// loading it. Only on the song-list route; a lesson prescribes its own
    /// harp and the guided tour drives itself.
    HarpCheck,
    Options,
    Theme,
    /// Options → Lessons & songs: the lesson and song repositories, their
    /// updates, adding and removing them (`pages::content_sources`).
    ContentSources,
    /// The curriculum, and the only view of it: a spine of unit nodes with
    /// each unit's own lessons hanging below it, prerequisite edges drawn
    /// inside a unit (see `harmonicon-lessons`).
    LessonTree,
    /// Loads the active instrument's curriculum, then opens the tree.
    LessonInstrument,
    /// One lesson's instructional page (+ Start for chart-backed lessons).
    LessonReader,
    /// The "Jam Session" choice on the Play menu lands here first: pick a
    /// real song (`ArtistList`) or synthesize one (`JamGenerate`) — see
    /// `pages::jam_session::setup_jam_session_menu`.
    JamSessionMenu,
    Tuner,
    /// Key/tempo picker for a synthesized Jam Session backing (see
    /// `harmonicon_jam::jam::backing`) — the no-existing-song alternative to
    /// `ArtistList`'s real-song Jam Session flow.
    JamGenerate,
    /// Documentation link, Tutorial, first-time setup, and Credits — see
    /// `pages::help_about::setup_help_about_menu`.
    HelpAbout,
}

/// Escape navigates back one level in the menu hierarchy, mirroring each
/// page's own "Back" button target. `Main` has no parent, so it's a no-op
/// there.
pub(crate) fn handle_menu_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    page: Res<State<MenuPage>>,
    mode: Res<GameplayMode>,
    confirmed: Res<harmonicon_app::app::InstrumentConfirmed>,
    mut welcome: ResMut<harmonicon_app::app::WelcomeFlow>,
    mut next_page: ResMut<NextState<MenuPage>>,
) {
    if !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }
    let target = match page.get() {
        MenuPage::Main => return,
        // Before the first choice there is no menu behind this page.
        MenuPage::InstrumentSelect if !confirmed.0 => return,
        MenuPage::InstrumentSelect => MenuPage::Main,
        // Escape is the keyboard equivalent of the page's own "Skip for now".
        MenuPage::Welcome => MenuPage::Main,
        // Options and the lesson tree are two of the welcome flow's steps:
        // a player who came from Welcome goes back there for the next one.
        MenuPage::Options => {
            welcome.back_target(MenuPage::Main, MenuPage::Welcome, |w| w.mic_done = true)
        }
        MenuPage::LessonInstrument => {
            welcome.back_target(MenuPage::Play, MenuPage::Welcome, |w| w.lesson_done = true)
        }
        MenuPage::LessonTree => {
            welcome.back_target(MenuPage::Play, MenuPage::Welcome, |w| w.lesson_done = true)
        }
        MenuPage::Play | MenuPage::HelpAbout => MenuPage::Main,
        MenuPage::JamSessionMenu | MenuPage::Tuner => MenuPage::Play,
        MenuPage::ArtistList => match *mode {
            GameplayMode::JamSession => MenuPage::JamSessionMenu,
            GameplayMode::Play2D => MenuPage::Play,
        },
        MenuPage::JamGenerate => MenuPage::JamSessionMenu,
        MenuPage::HarpCheck => MenuPage::ArtistList,
        MenuPage::Theme | MenuPage::ContentSources => MenuPage::Options,
        MenuPage::LessonReader => MenuPage::LessonTree,
    };
    next_page.set(target);
}

pub(crate) fn check_loading(
    selected: Res<SelectedSong>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if asset_server.is_loaded_with_dependencies(selected.0.id()) {
        info!("Song loaded — starting game");
        next_state.set(AppState::Playing);
    }
}

/// On entering the menu, jumps to the song list if a song was just quit
/// ("Quit Song" returns to the list, not the main menu); otherwise opens
/// the default page (Main) unless a return-to flag says otherwise. A
/// finished/quit *lesson* run returns to the lesson tree instead, and its
/// [`LessonContext`] ends here — the boundary where a lesson run stops
/// being in flight (Results→Retry never passes through the menu, so
/// retries keep their context).
pub(crate) fn route_menu_entry(
    tour: Option<Res<tutorial::TutorialTour>>,
    lesson: Option<Res<harmonicon_song::lessons::LessonContext>>,
    generated_jam: Option<Res<harmonicon_app::app::GeneratedJamSession>>,
    mut first_run: ResMut<harmonicon_app::profile::FirstRun>,
    confirmed: Res<harmonicon_app::app::InstrumentConfirmed>,
    mine: Res<MyInstruments>,
    mut ret_song: ResMut<ReturnToSongList>,
    mut ret_opts: ResMut<ReturnToOptions>,
    mut ret_play: ResMut<ReturnToPlay>,
    mut ret_help: ResMut<ReturnToHelpAbout>,
    mut welcome: ResMut<harmonicon_app::app::WelcomeFlow>,
    mut next_page: ResMut<NextState<MenuPage>>,
    mut commands: Commands,
) {
    // The guided tour takes full priority over every other routing flag
    // below while it's running — a tour step re-entering `Menu` (e.g. after
    // a live-gameplay step) must land wherever *the tour* says, not
    // wherever an unrelated, possibly-stale flag from before the tour
    // started says. Those flags are left untouched (not consumed) rather
    // than acted on, so whichever one would have applied still does once
    // the tour actually ends.
    if let Some(tour) = tour {
        next_page.set(tutorial::tour_menu_landing(&tour));
        if tutorial::tour_finished(&tour) {
            // A tour started from Welcome lands back on Welcome (its
            // `return_to`), and that page marks the step as taken.
            if tour.return_to == MenuPage::Welcome {
                welcome.tour_done = true;
            }
            commands.remove_resource::<tutorial::TutorialTour>();
        }
        return;
    }
    // Ahead of every flag below, but *behind* the tour: the welcome page's
    // own "Take the tour" button starts a tour and then re-enters `Menu`,
    // which would otherwise bounce straight back to Welcome and strand the
    // player. Consumed on the first pass, so returning to the menu later in
    // the same session lands on `Main` like any other visit.
    // The full app leaves FirstRun for the instrument choice to consume.
    if mine.fixed_instrument.is_none() && !confirmed.0 {
        next_page.set(MenuPage::InstrumentSelect);
        return;
    }
    if first_run.0 {
        first_run.0 = false;
        next_page.set(MenuPage::Welcome);
        return;
    }
    // Cleared on every route back to the menu, whatever page we land on: it
    // is a statement about the *current* `SelectedSong` and nothing else,
    // and a stale one would send the next ordinary song straight past
    // `SongLoading` without waiting for it to load.
    commands.remove_resource::<harmonicon_app::app::GeneratedSong>();

    if lesson.is_some() {
        commands.remove_resource::<harmonicon_song::lessons::LessonContext>();
        // "Quit Song" sets this unconditionally; for a lesson run the tree
        // is the right place to land, so the flag is consumed here.
        ret_song.0 = false;
        next_page.set(MenuPage::LessonTree);
    } else if generated_jam.is_some() {
        commands.remove_resource::<harmonicon_app::app::GeneratedJamSession>();
        // Same reasoning as the lesson branch above: a generated jam never
        // went through the song list, so land back on its own setup page
        // instead (ready to jam again with one click).
        ret_song.0 = false;
        next_page.set(MenuPage::JamGenerate);
    } else if ret_song.0 {
        ret_song.0 = false;
        next_page.set(MenuPage::ArtistList);
    } else if ret_opts.0 {
        ret_opts.0 = false;
        next_page.set(MenuPage::Options);
    } else if ret_play.0 {
        ret_play.0 = false;
        next_page.set(MenuPage::Play);
    } else if ret_help.0 {
        ret_help.0 = false;
        next_page.set(MenuPage::HelpAbout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use harmonicon_app::app::{ReturnToHelpAbout, ReturnToOptions, ReturnToPlay, ReturnToSongList};
    use harmonicon_app::profile::FirstRun;

    /// An app with every resource `route_menu_entry` reads, in `Menu` with
    /// the sub-state active, and the system wired to run once per `update`.
    fn routing_app(first_run: bool) -> App {
        routing_app_with(first_run, true)
    }

    fn routing_app_with(first_run: bool, confirmed: bool) -> App {
        routing_app_with_instruments(first_run, confirmed, MyInstruments::default())
    }

    fn routing_app_with_instruments(
        first_run: bool,
        confirmed: bool,
        instruments: MyInstruments,
    ) -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<AppState>()
            .add_sub_state::<MenuPage>()
            .insert_resource(FirstRun(first_run))
            .init_resource::<ReturnToSongList>()
            .init_resource::<ReturnToOptions>()
            .init_resource::<ReturnToPlay>()
            .init_resource::<ReturnToHelpAbout>()
            .init_resource::<harmonicon_app::app::WelcomeFlow>()
            .insert_resource(instruments)
            .insert_resource(harmonicon_app::app::InstrumentConfirmed(confirmed))
            .add_systems(Update, route_menu_entry);
        app.world_mut().resource_mut::<NextState<AppState>>().set(AppState::Menu);
        app.update();
        app
    }

    fn current_page(app: &App) -> MenuPage {
        app.world().resource::<State<MenuPage>>().get().clone()
    }

    #[test]
    fn a_first_launch_lands_on_the_welcome_page() {
        let mut app = routing_app(true);
        app.update();
        assert_eq!(current_page(&app), MenuPage::Welcome);
    }

    #[test]
    fn the_welcome_page_is_shown_only_once_per_session() {
        let mut app = routing_app(true);
        app.update();
        assert_eq!(current_page(&app), MenuPage::Welcome);
        assert!(
            !app.world().resource::<FirstRun>().0,
            "FirstRun must be consumed on the first routing pass, or every \
             later return to the menu would bounce back to Welcome"
        );

        // Simulate leaving the menu and coming back, the way quitting a song
        // does: routing runs again and must now behave like any other visit.
        app.world_mut().resource_mut::<NextState<MenuPage>>().set(MenuPage::Play);
        app.update();
        app.update();
        assert_eq!(current_page(&app), MenuPage::Play);
    }

    #[test]
    fn a_returning_player_lands_on_the_main_menu() {
        let mut app = routing_app(false);
        app.update();
        assert_eq!(current_page(&app), MenuPage::Main);
    }

    #[test]
    fn escape_leaves_the_welcome_page_for_the_main_menu() {
        // Mirrors the page's own "Skip for now" button. Welcome deliberately
        // has no header Back button, so if Escape didn't work it would trap a
        // keyboard user on the very first screen they ever see.
        let mut app = routing_app(true);
        app.add_systems(Update, handle_menu_escape)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<GameplayMode>();
        app.update();
        assert_eq!(current_page(&app), MenuPage::Welcome);

        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        app.update();
        app.update();
        assert_eq!(current_page(&app), MenuPage::Main);
    }

    /// Presses Escape on `page`, with `WelcomeFlow` as given, and returns the
    /// page landed on and the flow afterwards.
    fn escape_from(
        page: MenuPage,
        flow: harmonicon_app::app::WelcomeFlow,
    ) -> (MenuPage, harmonicon_app::app::WelcomeFlow) {
        let mut app = routing_app(false);
        app.add_systems(Update, handle_menu_escape)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<GameplayMode>();
        app.insert_resource(flow);
        app.world_mut().resource_mut::<NextState<MenuPage>>().set(page);
        app.update();
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        app.update();
        app.update();
        let flow = *app.world().resource::<harmonicon_app::app::WelcomeFlow>();
        (current_page(&app), flow)
    }

    #[test]
    fn a_welcome_step_returns_to_welcome_and_marks_itself_done() {
        use harmonicon_app::app::WelcomeFlow;
        let from_welcome = WelcomeFlow { return_to_welcome: true, ..Default::default() };
        let (page, flow) = escape_from(MenuPage::Options, from_welcome);
        assert_eq!(page, MenuPage::Welcome);
        assert!(flow.mic_done && !flow.return_to_welcome, "consumed: {flow:?}");

        let (page, flow) = escape_from(MenuPage::LessonInstrument, from_welcome);
        assert_eq!(page, MenuPage::Welcome);
        assert!(flow.lesson_done && !flow.return_to_welcome);
    }

    #[test]
    fn the_same_pages_go_where_they_always_did_outside_the_welcome_flow() {
        let (page, flow) = escape_from(MenuPage::Options, Default::default());
        assert_eq!(page, MenuPage::Main);
        assert!(!flow.mic_done);
        let (page, _) = escape_from(MenuPage::LessonInstrument, Default::default());
        assert_eq!(page, MenuPage::Play);
        // The tree's Back skips the loading gate, which would reopen it.
        let (page, _) = escape_from(MenuPage::LessonTree, Default::default());
        assert_eq!(page, MenuPage::Play);
    }

    #[test]
    fn every_launch_opens_on_the_instrument_screen_before_welcome() {
        let mut app = routing_app_with(true, false);
        app.update();
        assert_eq!(current_page(&app), MenuPage::InstrumentSelect);
        assert!(app.world().resource::<FirstRun>().0, "Welcome still follows the choice");
    }

    #[test]
    fn a_fixed_instrument_routes_directly_to_welcome_or_main() {
        use harmonicon_core::instrument::InstrumentKind;

        for kind in InstrumentKind::ALL {
            for (first_run, expected) in [(true, MenuPage::Welcome), (false, MenuPage::Main)] {
                let mut app = routing_app_with_instruments(
                    first_run,
                    false,
                    MyInstruments {
                        active: Some(InstrumentKind::Guitar),
                        fixed_instrument: Some(kind),
                        ..default()
                    },
                );
                app.update();
                assert_eq!(current_page(&app), expected, "{kind:?}");
            }
        }
    }

    #[test]
    fn escape_cannot_skip_the_first_instrument_choice() {
        let flow_app = |confirmed| {
            let mut app = routing_app_with(false, confirmed);
            app.add_systems(Update, handle_menu_escape)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<GameplayMode>();
            app.world_mut().resource_mut::<NextState<MenuPage>>().set(MenuPage::InstrumentSelect);
            app.update();
            app.update();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
            app.update();
            app.update();
            current_page(&app)
        };
        assert_eq!(flow_app(false), MenuPage::InstrumentSelect);
        assert_eq!(flow_app(true), MenuPage::Main);
    }
}
