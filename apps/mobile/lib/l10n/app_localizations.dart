import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_vi.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('vi'),
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'Orrery Remote'**
  String get appTitle;

  /// No description provided for @spikeTooltip.
  ///
  /// In en, this message translates to:
  /// **'Terminal benchmark'**
  String get spikeTooltip;

  /// No description provided for @pairMachine.
  ///
  /// In en, this message translates to:
  /// **'Pair a computer'**
  String get pairMachine;

  /// No description provided for @noMachines.
  ///
  /// In en, this message translates to:
  /// **'No computer paired yet'**
  String get noMachines;

  /// No description provided for @noMachinesHint.
  ///
  /// In en, this message translates to:
  /// **'Open Settings > Remote in Orrery on your computer and scan the QR code.'**
  String get noMachinesHint;

  /// No description provided for @forgetTitle.
  ///
  /// In en, this message translates to:
  /// **'Remove {name}?'**
  String forgetTitle(String name);

  /// No description provided for @forgetBody.
  ///
  /// In en, this message translates to:
  /// **'This phone forgets the computer and its cached data. You can pair again later.'**
  String get forgetBody;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @forget.
  ///
  /// In en, this message translates to:
  /// **'Remove'**
  String get forget;

  /// No description provided for @lastSeenAt.
  ///
  /// In en, this message translates to:
  /// **'Old data, {time}'**
  String lastSeenAt(String time);

  /// No description provided for @panesCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =0{No panes} =1{1 pane} other{{count} panes}}'**
  String panesCount(int count);

  /// No description provided for @needsYouCount.
  ///
  /// In en, this message translates to:
  /// **'{count} need you'**
  String needsYouCount(int count);

  /// No description provided for @runningCount.
  ///
  /// In en, this message translates to:
  /// **'{count} running'**
  String runningCount(int count);

  /// No description provided for @doneCount.
  ///
  /// In en, this message translates to:
  /// **'{count} done'**
  String doneCount(int count);

  /// No description provided for @subagentsCount.
  ///
  /// In en, this message translates to:
  /// **'{count} subagents'**
  String subagentsCount(int count);

  /// No description provided for @statusWorking.
  ///
  /// In en, this message translates to:
  /// **'Running'**
  String get statusWorking;

  /// No description provided for @statusSubagents.
  ///
  /// In en, this message translates to:
  /// **'Subagents running'**
  String get statusSubagents;

  /// No description provided for @statusAsked.
  ///
  /// In en, this message translates to:
  /// **'Needs permission'**
  String get statusAsked;

  /// No description provided for @statusFailed.
  ///
  /// In en, this message translates to:
  /// **'Failed'**
  String get statusFailed;

  /// No description provided for @statusDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get statusDone;

  /// No description provided for @statusStarting.
  ///
  /// In en, this message translates to:
  /// **'Starting'**
  String get statusStarting;

  /// No description provided for @statusEnded.
  ///
  /// In en, this message translates to:
  /// **'Ended'**
  String get statusEnded;

  /// No description provided for @statusParked.
  ///
  /// In en, this message translates to:
  /// **'Parked'**
  String get statusParked;

  /// No description provided for @statusIdle.
  ///
  /// In en, this message translates to:
  /// **'Idle'**
  String get statusIdle;

  /// No description provided for @linkIdle.
  ///
  /// In en, this message translates to:
  /// **'Not connected'**
  String get linkIdle;

  /// No description provided for @linkDiscovering.
  ///
  /// In en, this message translates to:
  /// **'Looking for computer'**
  String get linkDiscovering;

  /// No description provided for @linkHandshaking.
  ///
  /// In en, this message translates to:
  /// **'Connecting'**
  String get linkHandshaking;

  /// No description provided for @linkLan.
  ///
  /// In en, this message translates to:
  /// **'LAN'**
  String get linkLan;

  /// No description provided for @linkRelay.
  ///
  /// In en, this message translates to:
  /// **'Relay'**
  String get linkRelay;

  /// No description provided for @linkReconnecting.
  ///
  /// In en, this message translates to:
  /// **'Reconnecting, try {attempt}'**
  String linkReconnecting(int attempt);

  /// No description provided for @linkOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline'**
  String get linkOffline;

  /// No description provided for @linkProtoTooOld.
  ///
  /// In en, this message translates to:
  /// **'Update needed'**
  String get linkProtoTooOld;

  /// No description provided for @linkRevoked.
  ///
  /// In en, this message translates to:
  /// **'Revoked'**
  String get linkRevoked;

  /// No description provided for @reasonDesktopAbsent.
  ///
  /// In en, this message translates to:
  /// **'The computer is not reachable through the relay.'**
  String get reasonDesktopAbsent;

  /// No description provided for @reasonRemoteOff.
  ///
  /// In en, this message translates to:
  /// **'Remote is turned off on the computer.'**
  String get reasonRemoteOff;

  /// No description provided for @reasonRestarting.
  ///
  /// In en, this message translates to:
  /// **'The computer is restarting Orrery.'**
  String get reasonRestarting;

  /// No description provided for @reasonTokenExpired.
  ///
  /// In en, this message translates to:
  /// **'Relay access expired. Join the same Wi-Fi once to renew it.'**
  String get reasonTokenExpired;

  /// No description provided for @reasonRateLimited.
  ///
  /// In en, this message translates to:
  /// **'Too many attempts. Waiting before retrying.'**
  String get reasonRateLimited;

  /// No description provided for @reasonNetworkLost.
  ///
  /// In en, this message translates to:
  /// **'No network on this phone.'**
  String get reasonNetworkLost;

  /// No description provided for @reasonNoRoute.
  ///
  /// In en, this message translates to:
  /// **'No route to the computer.'**
  String get reasonNoRoute;

  /// No description provided for @reasonHandshakeFailed.
  ///
  /// In en, this message translates to:
  /// **'Secure handshake failed.'**
  String get reasonHandshakeFailed;

  /// No description provided for @offlineBanner.
  ///
  /// In en, this message translates to:
  /// **'Computer offline, data from {time}'**
  String offlineBanner(String time);

  /// No description provided for @offlineNoData.
  ///
  /// In en, this message translates to:
  /// **'Computer offline, no saved data'**
  String get offlineNoData;

  /// No description provided for @retry.
  ///
  /// In en, this message translates to:
  /// **'Retry'**
  String get retry;

  /// No description provided for @errDenied.
  ///
  /// In en, this message translates to:
  /// **'The computer refused this action.'**
  String get errDenied;

  /// No description provided for @errBusy.
  ///
  /// In en, this message translates to:
  /// **'The pane is busy. Try again in a moment.'**
  String get errBusy;

  /// No description provided for @errLimit.
  ///
  /// In en, this message translates to:
  /// **'Limit reached.'**
  String get errLimit;

  /// No description provided for @errNotFound.
  ///
  /// In en, this message translates to:
  /// **'Not found. It may have been closed.'**
  String get errNotFound;

  /// No description provided for @errInvalid.
  ///
  /// In en, this message translates to:
  /// **'Invalid request.'**
  String get errInvalid;

  /// No description provided for @errTimeout.
  ///
  /// In en, this message translates to:
  /// **'The computer did not answer in time.'**
  String get errTimeout;

  /// No description provided for @errOffline.
  ///
  /// In en, this message translates to:
  /// **'Computer offline.'**
  String get errOffline;

  /// No description provided for @errRate.
  ///
  /// In en, this message translates to:
  /// **'Too many commands. Slow down.'**
  String get errRate;

  /// No description provided for @errNeedsAuth.
  ///
  /// In en, this message translates to:
  /// **'This command needs device authentication. Update the app to send it.'**
  String get errNeedsAuth;

  /// No description provided for @errProto.
  ///
  /// In en, this message translates to:
  /// **'App and desktop versions do not match.'**
  String get errProto;

  /// No description provided for @errInternal.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong on the computer.'**
  String get errInternal;

  /// No description provided for @revokedTitle.
  ///
  /// In en, this message translates to:
  /// **'The computer revoked this phone'**
  String get revokedTitle;

  /// No description provided for @revokedBody.
  ///
  /// In en, this message translates to:
  /// **'Saved data was deleted. Pair again from Settings > Remote on the computer.'**
  String get revokedBody;

  /// No description provided for @removeMachine.
  ///
  /// In en, this message translates to:
  /// **'Remove computer'**
  String get removeMachine;

  /// No description provided for @protoTitle.
  ///
  /// In en, this message translates to:
  /// **'Update the app or the desktop'**
  String get protoTitle;

  /// No description provided for @protoBody.
  ///
  /// In en, this message translates to:
  /// **'This app and Orrery on the computer speak different protocol versions.'**
  String get protoBody;

  /// No description provided for @back.
  ///
  /// In en, this message translates to:
  /// **'Back'**
  String get back;

  /// No description provided for @confirmMore.
  ///
  /// In en, this message translates to:
  /// **'{count} more waiting'**
  String confirmMore(int count);

  /// No description provided for @confirmExpires.
  ///
  /// In en, this message translates to:
  /// **'Cancels itself in {seconds} s'**
  String confirmExpires(int seconds);

  /// No description provided for @missionControl.
  ///
  /// In en, this message translates to:
  /// **'Mission Control'**
  String get missionControl;

  /// No description provided for @inbox.
  ///
  /// In en, this message translates to:
  /// **'Inbox'**
  String get inbox;

  /// No description provided for @more.
  ///
  /// In en, this message translates to:
  /// **'More'**
  String get more;

  /// No description provided for @reopenPane.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =0{Reopen closed pane} other{Reopen closed pane ({count})}}'**
  String reopenPane(int count);

  /// No description provided for @openPane.
  ///
  /// In en, this message translates to:
  /// **'Open pane'**
  String get openPane;

  /// No description provided for @workspaceLoading.
  ///
  /// In en, this message translates to:
  /// **'Loading workspace'**
  String get workspaceLoading;

  /// No description provided for @workspaceEmpty.
  ///
  /// In en, this message translates to:
  /// **'Workspace is empty'**
  String get workspaceEmpty;

  /// No description provided for @workspaceEmptyHint.
  ///
  /// In en, this message translates to:
  /// **'Open a pane to start working from your phone.'**
  String get workspaceEmptyHint;

  /// No description provided for @otherProject.
  ///
  /// In en, this message translates to:
  /// **'No project'**
  String get otherProject;

  /// No description provided for @inboxEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing needs you'**
  String get inboxEmpty;

  /// No description provided for @inboxEmptyHint.
  ///
  /// In en, this message translates to:
  /// **'Permission requests and finished work show up here.'**
  String get inboxEmptyHint;

  /// No description provided for @inboxWaiting.
  ///
  /// In en, this message translates to:
  /// **'waiting for you'**
  String get inboxWaiting;

  /// No description provided for @inboxDone.
  ///
  /// In en, this message translates to:
  /// **'finished'**
  String get inboxDone;

  /// No description provided for @inboxGroupMenu.
  ///
  /// In en, this message translates to:
  /// **'Waiting on a menu'**
  String get inboxGroupMenu;

  /// No description provided for @inboxGroupPermission.
  ///
  /// In en, this message translates to:
  /// **'Asking permission'**
  String get inboxGroupPermission;

  /// No description provided for @inboxGroupQuestion.
  ///
  /// In en, this message translates to:
  /// **'Questions'**
  String get inboxGroupQuestion;

  /// No description provided for @inboxGroupClash.
  ///
  /// In en, this message translates to:
  /// **'Same file'**
  String get inboxGroupClash;

  /// No description provided for @inboxGroupError.
  ///
  /// In en, this message translates to:
  /// **'Errors'**
  String get inboxGroupError;

  /// No description provided for @inboxGroupNote.
  ///
  /// In en, this message translates to:
  /// **'Agent notes'**
  String get inboxGroupNote;

  /// No description provided for @inboxGroupDone.
  ///
  /// In en, this message translates to:
  /// **'Done, not seen'**
  String get inboxGroupDone;

  /// No description provided for @inboxReasonMenu.
  ///
  /// In en, this message translates to:
  /// **'Waiting for a menu choice'**
  String get inboxReasonMenu;

  /// No description provided for @inboxReasonPermission.
  ///
  /// In en, this message translates to:
  /// **'Asking permission'**
  String get inboxReasonPermission;

  /// No description provided for @inboxReasonQuestion.
  ///
  /// In en, this message translates to:
  /// **'Waiting for your answer'**
  String get inboxReasonQuestion;

  /// No description provided for @inboxReasonClash.
  ///
  /// In en, this message translates to:
  /// **'Editing {file} with {peer}'**
  String inboxReasonClash(String file, String peer);

  /// No description provided for @inboxReasonFailed.
  ///
  /// In en, this message translates to:
  /// **'Failed'**
  String get inboxReasonFailed;

  /// No description provided for @inboxReasonLoop.
  ///
  /// In en, this message translates to:
  /// **'Failing the same way again and again'**
  String get inboxReasonLoop;

  /// No description provided for @inboxReasonChecks.
  ///
  /// In en, this message translates to:
  /// **'Checks failed in its folder'**
  String get inboxReasonChecks;

  /// No description provided for @inboxReasonStuck.
  ///
  /// In en, this message translates to:
  /// **'Quiet while working'**
  String get inboxReasonStuck;

  /// No description provided for @inboxReasonNote.
  ///
  /// In en, this message translates to:
  /// **'Left you a note'**
  String get inboxReasonNote;

  /// No description provided for @inboxReasonDone.
  ///
  /// In en, this message translates to:
  /// **'Finished, not looked at yet'**
  String get inboxReasonDone;

  /// No description provided for @filterAll.
  ///
  /// In en, this message translates to:
  /// **'All'**
  String get filterAll;

  /// No description provided for @filterNeeds.
  ///
  /// In en, this message translates to:
  /// **'Needs you'**
  String get filterNeeds;

  /// No description provided for @filterRunning.
  ///
  /// In en, this message translates to:
  /// **'Running'**
  String get filterRunning;

  /// No description provided for @filterDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get filterDone;

  /// No description provided for @filterIdle.
  ///
  /// In en, this message translates to:
  /// **'Idle'**
  String get filterIdle;

  /// No description provided for @missionEmpty.
  ///
  /// In en, this message translates to:
  /// **'No pane matches this filter'**
  String get missionEmpty;

  /// No description provided for @tabClosed.
  ///
  /// In en, this message translates to:
  /// **'This tab was closed on the computer'**
  String get tabClosed;

  /// No description provided for @linkUnknownMachine.
  ///
  /// In en, this message translates to:
  /// **'This computer is not paired on this phone'**
  String get linkUnknownMachine;

  /// No description provided for @linkPaneGone.
  ///
  /// In en, this message translates to:
  /// **'That pane is no longer open'**
  String get linkPaneGone;

  /// No description provided for @paneClosed.
  ///
  /// In en, this message translates to:
  /// **'The pane you were viewing was closed'**
  String get paneClosed;

  /// No description provided for @tabActions.
  ///
  /// In en, this message translates to:
  /// **'Tab actions'**
  String get tabActions;

  /// No description provided for @renameTab.
  ///
  /// In en, this message translates to:
  /// **'Rename tab'**
  String get renameTab;

  /// No description provided for @renameSession.
  ///
  /// In en, this message translates to:
  /// **'Rename session'**
  String get renameSession;

  /// No description provided for @renameSessionHint.
  ///
  /// In en, this message translates to:
  /// **'Empty = original title'**
  String get renameSessionHint;

  /// No description provided for @renameMachine.
  ///
  /// In en, this message translates to:
  /// **'Rename computer'**
  String get renameMachine;

  /// No description provided for @renameMachineHint.
  ///
  /// In en, this message translates to:
  /// **'Empty = name set on the computer'**
  String get renameMachineHint;

  /// No description provided for @machineOriginal.
  ///
  /// In en, this message translates to:
  /// **'Named {name} on the computer'**
  String machineOriginal(String name);

  /// No description provided for @renameHint.
  ///
  /// In en, this message translates to:
  /// **'Empty = default name'**
  String get renameHint;

  /// No description provided for @save.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get save;

  /// No description provided for @movePane.
  ///
  /// In en, this message translates to:
  /// **'Move pane to another tab'**
  String get movePane;

  /// No description provided for @compact.
  ///
  /// In en, this message translates to:
  /// **'Compact'**
  String get compact;

  /// No description provided for @compactTitle.
  ///
  /// In en, this message translates to:
  /// **'Compact this agent?'**
  String get compactTitle;

  /// No description provided for @compactBody.
  ///
  /// In en, this message translates to:
  /// **'Orrery sends the handoff prompt and /compact into this pane.'**
  String get compactBody;

  /// No description provided for @closePane.
  ///
  /// In en, this message translates to:
  /// **'Close pane'**
  String get closePane;

  /// No description provided for @closePaneTitle.
  ///
  /// In en, this message translates to:
  /// **'Close {title}?'**
  String closePaneTitle(String title);

  /// No description provided for @closePaneBody.
  ///
  /// In en, this message translates to:
  /// **'The pane closes on the computer too. You can reopen it from the menu.'**
  String get closePaneBody;

  /// No description provided for @tapToView.
  ///
  /// In en, this message translates to:
  /// **'Tap to view'**
  String get tapToView;

  /// No description provided for @typerYou.
  ///
  /// In en, this message translates to:
  /// **'You are typing'**
  String get typerYou;

  /// No description provided for @typerViewOnly.
  ///
  /// In en, this message translates to:
  /// **'View only'**
  String get typerViewOnly;

  /// No description provided for @typeDirect.
  ///
  /// In en, this message translates to:
  /// **'Type straight into the terminal'**
  String get typeDirect;

  /// No description provided for @inputHint.
  ///
  /// In en, this message translates to:
  /// **'Message or command'**
  String get inputHint;

  /// No description provided for @inputOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline, cannot type'**
  String get inputOffline;

  /// No description provided for @send.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get send;

  /// No description provided for @answerYes.
  ///
  /// In en, this message translates to:
  /// **'Yes'**
  String get answerYes;

  /// No description provided for @answerYesAlways.
  ///
  /// In en, this message translates to:
  /// **'Yes, always'**
  String get answerYesAlways;

  /// No description provided for @answerNo.
  ///
  /// In en, this message translates to:
  /// **'No'**
  String get answerNo;

  /// No description provided for @answerEsc.
  ///
  /// In en, this message translates to:
  /// **'Esc'**
  String get answerEsc;

  /// No description provided for @paneNotTerminal.
  ///
  /// In en, this message translates to:
  /// **'This pane is not a terminal. Open it on the computer.'**
  String get paneNotTerminal;

  /// No description provided for @attachLimit.
  ///
  /// In en, this message translates to:
  /// **'Only 4 terminals can be watched at once. Close one first.'**
  String get attachLimit;

  /// No description provided for @sessionEnded.
  ///
  /// In en, this message translates to:
  /// **'Session ended (code {code})'**
  String sessionEnded(int code);

  /// No description provided for @sessionLost.
  ///
  /// In en, this message translates to:
  /// **'Lost the terminal on the computer'**
  String get sessionLost;

  /// No description provided for @pickProject.
  ///
  /// In en, this message translates to:
  /// **'Project'**
  String get pickProject;

  /// No description provided for @noProjects.
  ///
  /// In en, this message translates to:
  /// **'No project yet. Add favorites on the computer first.'**
  String get noProjects;

  /// No description provided for @pickAgent.
  ///
  /// In en, this message translates to:
  /// **'Open with'**
  String get pickAgent;

  /// No description provided for @shell.
  ///
  /// In en, this message translates to:
  /// **'Shell'**
  String get shell;

  /// No description provided for @promptOptional.
  ///
  /// In en, this message translates to:
  /// **'Prompt (optional)'**
  String get promptOptional;

  /// No description provided for @promptHint.
  ///
  /// In en, this message translates to:
  /// **'What should the agent do first?'**
  String get promptHint;

  /// No description provided for @submitNow.
  ///
  /// In en, this message translates to:
  /// **'Send it right away'**
  String get submitNow;

  /// No description provided for @submitNowHint.
  ///
  /// In en, this message translates to:
  /// **'Off: the prompt is only typed in, you press Enter later.'**
  String get submitNowHint;

  /// No description provided for @openPaneAction.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get openPaneAction;

  /// No description provided for @paneOpened.
  ///
  /// In en, this message translates to:
  /// **'Pane opened'**
  String get paneOpened;

  /// No description provided for @pairBadQr.
  ///
  /// In en, this message translates to:
  /// **'Invalid QR code'**
  String get pairBadQr;

  /// No description provided for @pairExpired.
  ///
  /// In en, this message translates to:
  /// **'QR code expired. Create a new one on the computer.'**
  String get pairExpired;

  /// No description provided for @pairNoRoute.
  ///
  /// In en, this message translates to:
  /// **'Cannot find the computer on this Wi-Fi.'**
  String get pairNoRoute;

  /// No description provided for @pairNetwork.
  ///
  /// In en, this message translates to:
  /// **'Connection lost while pairing. Scan again.'**
  String get pairNetwork;

  /// No description provided for @pairKeyMismatch.
  ///
  /// In en, this message translates to:
  /// **'Computer key does not match the QR code. Pairing stopped.'**
  String get pairKeyMismatch;

  /// No description provided for @pairTimeout.
  ///
  /// In en, this message translates to:
  /// **'The computer did not answer in time.'**
  String get pairTimeout;

  /// No description provided for @pairDenied.
  ///
  /// In en, this message translates to:
  /// **'The computer refused the pairing.'**
  String get pairDenied;

  /// No description provided for @pairProtocol.
  ///
  /// In en, this message translates to:
  /// **'Protocol error while pairing.'**
  String get pairProtocol;

  /// No description provided for @pairing.
  ///
  /// In en, this message translates to:
  /// **'Pairing...'**
  String get pairing;

  /// No description provided for @pairViaLan.
  ///
  /// In en, this message translates to:
  /// **'Pairing over Wi-Fi (LAN)...'**
  String get pairViaLan;

  /// No description provided for @pairViaRelay.
  ///
  /// In en, this message translates to:
  /// **'Not on the same network, pairing through the relay...'**
  String get pairViaRelay;

  /// No description provided for @pushTitle.
  ///
  /// In en, this message translates to:
  /// **'Notifications'**
  String get pushTitle;

  /// No description provided for @pushHint.
  ///
  /// In en, this message translates to:
  /// **'Alert me when a pane needs me while the app is closed.'**
  String get pushHint;

  /// No description provided for @pushNotSetUp.
  ///
  /// In en, this message translates to:
  /// **'Not set up on the desktop. Add a Firebase project in Orrery Settings > Remote.'**
  String get pushNotSetUp;

  /// No description provided for @pushForeign.
  ///
  /// In en, this message translates to:
  /// **'This computer uses a different Firebase project; notifications are off for it'**
  String get pushForeign;

  /// No description provided for @pushRevoked.
  ///
  /// In en, this message translates to:
  /// **'Notification permission is off in the system settings.'**
  String get pushRevoked;

  /// No description provided for @pushDenied.
  ///
  /// In en, this message translates to:
  /// **'Notification permission was refused. Allow it in the system settings.'**
  String get pushDenied;

  /// No description provided for @pushUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Notifications are not available in this build.'**
  String get pushUnavailable;

  /// No description provided for @pushContent.
  ///
  /// In en, this message translates to:
  /// **'Include content'**
  String get pushContent;

  /// No description provided for @pushContentHint.
  ///
  /// In en, this message translates to:
  /// **'Show the agent, session, project and the question in the notification. Off: fixed text only.'**
  String get pushContentHint;

  /// No description provided for @pushFixedDoneTitle.
  ///
  /// In en, this message translates to:
  /// **'Agent finished'**
  String get pushFixedDoneTitle;

  /// No description provided for @pushFixedDoneBody.
  ///
  /// In en, this message translates to:
  /// **'A session finished its turn. Tap to open it.'**
  String get pushFixedDoneBody;

  /// No description provided for @pushFixedQuestionTitle.
  ///
  /// In en, this message translates to:
  /// **'Agent has a question'**
  String get pushFixedQuestionTitle;

  /// No description provided for @pushFixedQuestionBody.
  ///
  /// In en, this message translates to:
  /// **'A session is waiting for your answer. Tap to open it.'**
  String get pushFixedQuestionBody;

  /// No description provided for @pushFixedPermissionTitle.
  ///
  /// In en, this message translates to:
  /// **'Permission needed'**
  String get pushFixedPermissionTitle;

  /// No description provided for @pushFixedPermissionBody.
  ///
  /// In en, this message translates to:
  /// **'A session needs your approval. Tap to open it.'**
  String get pushFixedPermissionBody;

  /// No description provided for @pushFixedErrorTitle.
  ///
  /// In en, this message translates to:
  /// **'Session error'**
  String get pushFixedErrorTitle;

  /// No description provided for @pushFixedErrorBody.
  ///
  /// In en, this message translates to:
  /// **'A session stopped with an error. Tap to open it.'**
  String get pushFixedErrorBody;

  /// No description provided for @pushFixedSecurityTitle.
  ///
  /// In en, this message translates to:
  /// **'Orrery security alert'**
  String get pushFixedSecurityTitle;

  /// No description provided for @pushFixedSecurityBody.
  ///
  /// In en, this message translates to:
  /// **'A new device, a blocked IP or a sign-in from a new place on your computer. Check Settings > Remote on the computer.'**
  String get pushFixedSecurityBody;

  /// No description provided for @pushFixedAttentionTitle.
  ///
  /// In en, this message translates to:
  /// **'Session needs attention'**
  String get pushFixedAttentionTitle;

  /// No description provided for @pushFixedAttentionBody.
  ///
  /// In en, this message translates to:
  /// **'A session needs you. Tap to open it.'**
  String get pushFixedAttentionBody;

  /// No description provided for @pushFixedRunningTitle.
  ///
  /// In en, this message translates to:
  /// **'Agent is working'**
  String get pushFixedRunningTitle;

  /// No description provided for @pushFixedRunningBody.
  ///
  /// In en, this message translates to:
  /// **'A session has been running for a while. Tap to open it.'**
  String get pushFixedRunningBody;

  /// No description provided for @pushFixedOpenTitle.
  ///
  /// In en, this message translates to:
  /// **'Opened from your computer'**
  String get pushFixedOpenTitle;

  /// No description provided for @pushFixedOpenBody.
  ///
  /// In en, this message translates to:
  /// **'Tap to open this pane.'**
  String get pushFixedOpenBody;

  /// No description provided for @pushRunningChannel.
  ///
  /// In en, this message translates to:
  /// **'Running sessions'**
  String get pushRunningChannel;

  /// No description provided for @pushActionOpen.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get pushActionOpen;

  /// No description provided for @pushActionStop.
  ///
  /// In en, this message translates to:
  /// **'Stop (Esc)'**
  String get pushActionStop;

  /// No description provided for @pushStoppedTitle.
  ///
  /// In en, this message translates to:
  /// **'Stopped'**
  String get pushStoppedTitle;

  /// No description provided for @pushStoppedBody.
  ///
  /// In en, this message translates to:
  /// **'Esc was sent to the pane.'**
  String get pushStoppedBody;

  /// No description provided for @stopConfirmTitle.
  ///
  /// In en, this message translates to:
  /// **'Stop this agent?'**
  String get stopConfirmTitle;

  /// No description provided for @stopConfirmBody.
  ///
  /// In en, this message translates to:
  /// **'Sends Esc to {pane}. The work in progress is interrupted.'**
  String stopConfirmBody(String pane);

  /// No description provided for @stopConfirmAction.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get stopConfirmAction;

  /// No description provided for @stopOffline.
  ///
  /// In en, this message translates to:
  /// **'No connection to the computer, Esc was not sent'**
  String get stopOffline;

  /// No description provided for @stopNotRunning.
  ///
  /// In en, this message translates to:
  /// **'The agent is no longer running, nothing was sent'**
  String get stopNotRunning;

  /// No description provided for @pushMenuStale.
  ///
  /// In en, this message translates to:
  /// **'The question changed, open the pane to see it'**
  String get pushMenuStale;

  /// No description provided for @pushFixedTestTitle.
  ///
  /// In en, this message translates to:
  /// **'Orrery'**
  String get pushFixedTestTitle;

  /// No description provided for @pushFixedTestBody.
  ///
  /// In en, this message translates to:
  /// **'Test notification from your computer. Push works.'**
  String get pushFixedTestBody;

  /// No description provided for @pairScanHint.
  ///
  /// In en, this message translates to:
  /// **'Scan the QR code in Orrery Settings'**
  String get pairScanHint;

  /// No description provided for @navWorkspace.
  ///
  /// In en, this message translates to:
  /// **'Workspace'**
  String get navWorkspace;

  /// No description provided for @vMonitor.
  ///
  /// In en, this message translates to:
  /// **'Monitor'**
  String get vMonitor;

  /// No description provided for @vMonitorEmpty.
  ///
  /// In en, this message translates to:
  /// **'No sessions on the computer right now.'**
  String get vMonitorEmpty;

  /// No description provided for @monLimitTitle.
  ///
  /// In en, this message translates to:
  /// **'Data too large to send'**
  String get monLimitTitle;

  /// No description provided for @monLimitBody.
  ///
  /// In en, this message translates to:
  /// **'The computer has {size} of monitor data, over the {max} limit per message. Close some old sessions on the computer, then Retry.'**
  String monLimitBody(String size, String max);

  /// No description provided for @monTrimmed.
  ///
  /// In en, this message translates to:
  /// **'Old data was left out to fit the size limit'**
  String get monTrimmed;

  /// No description provided for @vTokens.
  ///
  /// In en, this message translates to:
  /// **'{count} tokens'**
  String vTokens(String count);

  /// No description provided for @vContextPct.
  ///
  /// In en, this message translates to:
  /// **'context {percent}%'**
  String vContextPct(int percent);

  /// No description provided for @vNotInWorkspace.
  ///
  /// In en, this message translates to:
  /// **'This session is not open in the Workspace.'**
  String get vNotInWorkspace;

  /// No description provided for @vViewerMenu.
  ///
  /// In en, this message translates to:
  /// **'Explorer, Changes, Git Log, Run'**
  String get vViewerMenu;

  /// No description provided for @vExplorer.
  ///
  /// In en, this message translates to:
  /// **'Explorer'**
  String get vExplorer;

  /// No description provided for @vChanges.
  ///
  /// In en, this message translates to:
  /// **'Changes'**
  String get vChanges;

  /// No description provided for @vGitLog.
  ///
  /// In en, this message translates to:
  /// **'Git Log'**
  String get vGitLog;

  /// No description provided for @vRun.
  ///
  /// In en, this message translates to:
  /// **'Run'**
  String get vRun;

  /// No description provided for @vRetry.
  ///
  /// In en, this message translates to:
  /// **'Retry'**
  String get vRetry;

  /// No description provided for @vErrNotRepo.
  ///
  /// In en, this message translates to:
  /// **'This folder is not a git repository.'**
  String get vErrNotRepo;

  /// No description provided for @vErrConflict.
  ///
  /// In en, this message translates to:
  /// **'The file changed on the computer.'**
  String get vErrConflict;

  /// No description provided for @vErrMissing.
  ///
  /// In en, this message translates to:
  /// **'The file no longer exists.'**
  String get vErrMissing;

  /// No description provided for @vErrTooLarge.
  ///
  /// In en, this message translates to:
  /// **'Too large to handle on the phone.'**
  String get vErrTooLarge;

  /// No description provided for @vErrExists.
  ///
  /// In en, this message translates to:
  /// **'That name already exists.'**
  String get vErrExists;

  /// No description provided for @vErrNotMerged.
  ///
  /// In en, this message translates to:
  /// **'The branch is not merged yet.'**
  String get vErrNotMerged;

  /// No description provided for @vErrCurrent.
  ///
  /// In en, this message translates to:
  /// **'This is the current branch.'**
  String get vErrCurrent;

  /// No description provided for @vErrNoUpstream.
  ///
  /// In en, this message translates to:
  /// **'The branch has no upstream.'**
  String get vErrNoUpstream;

  /// No description provided for @vErrNonFf.
  ///
  /// In en, this message translates to:
  /// **'Cannot fast-forward. Update from the computer.'**
  String get vErrNonFf;

  /// No description provided for @vErrAuth.
  ///
  /// In en, this message translates to:
  /// **'The remote refused the credentials.'**
  String get vErrAuth;

  /// No description provided for @vErrNothing.
  ///
  /// In en, this message translates to:
  /// **'Nothing to commit.'**
  String get vErrNothing;

  /// No description provided for @vErrEmptyMessage.
  ///
  /// In en, this message translates to:
  /// **'Write a commit message first.'**
  String get vErrEmptyMessage;

  /// No description provided for @vErrPushed.
  ///
  /// In en, this message translates to:
  /// **'That commit is already pushed.'**
  String get vErrPushed;

  /// No description provided for @vErrHook.
  ///
  /// In en, this message translates to:
  /// **'A git hook rejected the commit.'**
  String get vErrHook;

  /// No description provided for @vErrFailed.
  ///
  /// In en, this message translates to:
  /// **'The command failed.'**
  String get vErrFailed;

  /// No description provided for @vCancelled.
  ///
  /// In en, this message translates to:
  /// **'Cancelled.'**
  String get vCancelled;

  /// No description provided for @vChecklist.
  ///
  /// In en, this message translates to:
  /// **'Pre-merge checklist'**
  String get vChecklist;

  /// No description provided for @vClEmpty.
  ///
  /// In en, this message translates to:
  /// **'No items yet. Agents and the computer add them.'**
  String get vClEmpty;

  /// No description provided for @vClReady.
  ///
  /// In en, this message translates to:
  /// **'Ready to merge'**
  String get vClReady;

  /// No description provided for @vClOpen.
  ///
  /// In en, this message translates to:
  /// **'{count} open'**
  String vClOpen(int count);

  /// No description provided for @vClByAgent.
  ///
  /// In en, this message translates to:
  /// **'Added by an agent'**
  String get vClByAgent;

  /// No description provided for @vClCheck.
  ///
  /// In en, this message translates to:
  /// **'Check'**
  String get vClCheck;

  /// No description provided for @vClNone.
  ///
  /// In en, this message translates to:
  /// **'No check script set'**
  String get vClNone;

  /// No description provided for @vClIdle.
  ///
  /// In en, this message translates to:
  /// **'Not run yet'**
  String get vClIdle;

  /// No description provided for @vClRunning.
  ///
  /// In en, this message translates to:
  /// **'Running'**
  String get vClRunning;

  /// No description provided for @vClPass.
  ///
  /// In en, this message translates to:
  /// **'Passed'**
  String get vClPass;

  /// No description provided for @vClFail.
  ///
  /// In en, this message translates to:
  /// **'Failed'**
  String get vClFail;

  /// No description provided for @vClStale.
  ///
  /// In en, this message translates to:
  /// **'Out of date, new commits since the run'**
  String get vClStale;

  /// No description provided for @vClRun.
  ///
  /// In en, this message translates to:
  /// **'Run check'**
  String get vClRun;

  /// No description provided for @vClRunStarted.
  ///
  /// In en, this message translates to:
  /// **'Check started on the computer'**
  String get vClRunStarted;

  /// No description provided for @vErrCheckRunning.
  ///
  /// In en, this message translates to:
  /// **'A check is already running on the computer.'**
  String get vErrCheckRunning;

  /// No description provided for @vErrNoScript.
  ///
  /// In en, this message translates to:
  /// **'Pick a check script on the computer first.'**
  String get vErrNoScript;

  /// No description provided for @vErrNoIntegration.
  ///
  /// In en, this message translates to:
  /// **'Turn on shell integration on the computer first.'**
  String get vErrNoIntegration;

  /// No description provided for @vErrCheckOff.
  ///
  /// In en, this message translates to:
  /// **'The checklist is not available for this folder.'**
  String get vErrCheckOff;

  /// No description provided for @vWaitConfirm.
  ///
  /// In en, this message translates to:
  /// **'Confirm on this phone to continue.'**
  String get vWaitConfirm;

  /// No description provided for @vFindFile.
  ///
  /// In en, this message translates to:
  /// **'Find file'**
  String get vFindFile;

  /// No description provided for @vFindFileHint.
  ///
  /// In en, this message translates to:
  /// **'Type part of a file name or path.'**
  String get vFindFileHint;

  /// No description provided for @vFindInFile.
  ///
  /// In en, this message translates to:
  /// **'Find in file'**
  String get vFindInFile;

  /// No description provided for @vNoMatches.
  ///
  /// In en, this message translates to:
  /// **'No matches'**
  String get vNoMatches;

  /// No description provided for @vPrevMatch.
  ///
  /// In en, this message translates to:
  /// **'Previous match'**
  String get vPrevMatch;

  /// No description provided for @vNextMatch.
  ///
  /// In en, this message translates to:
  /// **'Next match'**
  String get vNextMatch;

  /// No description provided for @vListTruncated.
  ///
  /// In en, this message translates to:
  /// **'The list is cut at the computer limit.'**
  String get vListTruncated;

  /// No description provided for @vFolderEmpty.
  ///
  /// In en, this message translates to:
  /// **'This folder is empty.'**
  String get vFolderEmpty;

  /// No description provided for @vEdit.
  ///
  /// In en, this message translates to:
  /// **'Edit'**
  String get vEdit;

  /// No description provided for @vSaved.
  ///
  /// In en, this message translates to:
  /// **'Saved'**
  String get vSaved;

  /// No description provided for @vDiscardEditsTitle.
  ///
  /// In en, this message translates to:
  /// **'Discard your edits?'**
  String get vDiscardEditsTitle;

  /// No description provided for @vDiscardEditsBody.
  ///
  /// In en, this message translates to:
  /// **'The changes you typed are not saved.'**
  String get vDiscardEditsBody;

  /// No description provided for @vKeepEditing.
  ///
  /// In en, this message translates to:
  /// **'Keep editing'**
  String get vKeepEditing;

  /// No description provided for @vDiscard.
  ///
  /// In en, this message translates to:
  /// **'Discard'**
  String get vDiscard;

  /// No description provided for @vFileTooBigPhone.
  ///
  /// In en, this message translates to:
  /// **'This file is too large for the phone.'**
  String get vFileTooBigPhone;

  /// No description provided for @vFileBinary.
  ///
  /// In en, this message translates to:
  /// **'Binary file, cannot show it.'**
  String get vFileBinary;

  /// No description provided for @vFileImage.
  ///
  /// In en, this message translates to:
  /// **'Image file, open it on the computer.'**
  String get vFileImage;

  /// No description provided for @vFileTooLarge.
  ///
  /// In en, this message translates to:
  /// **'File is {size}, too large to open here.'**
  String vFileTooLarge(String size);

  /// No description provided for @vFileNotUtf8.
  ///
  /// In en, this message translates to:
  /// **'This file is not UTF-8 text, so it is read-only on the computer.'**
  String get vFileNotUtf8;

  /// No description provided for @vFileChangedOnDisk.
  ///
  /// In en, this message translates to:
  /// **'This file changed on the computer. Your edits were not saved.'**
  String get vFileChangedOnDisk;

  /// No description provided for @vCopied.
  ///
  /// In en, this message translates to:
  /// **'Copied'**
  String get vCopied;

  /// No description provided for @vCopyMine.
  ///
  /// In en, this message translates to:
  /// **'Copy my text'**
  String get vCopyMine;

  /// No description provided for @vReloadDiscard.
  ///
  /// In en, this message translates to:
  /// **'Reload, drop my edits'**
  String get vReloadDiscard;

  /// No description provided for @vDiffBinary.
  ///
  /// In en, this message translates to:
  /// **'Binary file, no text diff.'**
  String get vDiffBinary;

  /// No description provided for @vDiffTooLarge.
  ///
  /// In en, this message translates to:
  /// **'The diff is too large to show.'**
  String get vDiffTooLarge;

  /// No description provided for @vDiffEmpty.
  ///
  /// In en, this message translates to:
  /// **'No differences.'**
  String get vDiffEmpty;

  /// No description provided for @vUnchangedLines.
  ///
  /// In en, this message translates to:
  /// **'{count} unchanged lines'**
  String vUnchangedLines(int count);

  /// No description provided for @vChangesClean.
  ///
  /// In en, this message translates to:
  /// **'No changes. The working tree is clean.'**
  String get vChangesClean;

  /// No description provided for @vStaged.
  ///
  /// In en, this message translates to:
  /// **'Staged ({count})'**
  String vStaged(int count);

  /// No description provided for @vUnstaged.
  ///
  /// In en, this message translates to:
  /// **'Changes ({count})'**
  String vUnstaged(int count);

  /// No description provided for @vStageAll.
  ///
  /// In en, this message translates to:
  /// **'Stage all'**
  String get vStageAll;

  /// No description provided for @vUnstageAll.
  ///
  /// In en, this message translates to:
  /// **'Unstage all'**
  String get vUnstageAll;

  /// No description provided for @vStage.
  ///
  /// In en, this message translates to:
  /// **'Stage'**
  String get vStage;

  /// No description provided for @vUnstage.
  ///
  /// In en, this message translates to:
  /// **'Unstage'**
  String get vUnstage;

  /// No description provided for @vDiscardChanges.
  ///
  /// In en, this message translates to:
  /// **'Discard changes'**
  String get vDiscardChanges;

  /// No description provided for @vDetachedHead.
  ///
  /// In en, this message translates to:
  /// **'Detached HEAD'**
  String get vDetachedHead;

  /// No description provided for @vCommitMessage.
  ///
  /// In en, this message translates to:
  /// **'Commit message'**
  String get vCommitMessage;

  /// No description provided for @vCommit.
  ///
  /// In en, this message translates to:
  /// **'Commit'**
  String get vCommit;

  /// No description provided for @vCommitted.
  ///
  /// In en, this message translates to:
  /// **'Committed'**
  String get vCommitted;

  /// No description provided for @vNoCommits.
  ///
  /// In en, this message translates to:
  /// **'No commits yet.'**
  String get vNoCommits;

  /// No description provided for @vBranches.
  ///
  /// In en, this message translates to:
  /// **'Branches'**
  String get vBranches;

  /// No description provided for @vCommitDetail.
  ///
  /// In en, this message translates to:
  /// **'Commit'**
  String get vCommitDetail;

  /// No description provided for @vFilesChanged.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 file changed} other{{count} files changed}}'**
  String vFilesChanged(int count);

  /// No description provided for @vLocalBranches.
  ///
  /// In en, this message translates to:
  /// **'Local'**
  String get vLocalBranches;

  /// No description provided for @vRemoteBranches.
  ///
  /// In en, this message translates to:
  /// **'Remote'**
  String get vRemoteBranches;

  /// No description provided for @vTags.
  ///
  /// In en, this message translates to:
  /// **'Tags'**
  String get vTags;

  /// No description provided for @vFetch.
  ///
  /// In en, this message translates to:
  /// **'Fetch'**
  String get vFetch;

  /// No description provided for @vFetched.
  ///
  /// In en, this message translates to:
  /// **'Fetched'**
  String get vFetched;

  /// No description provided for @vNewBranch.
  ///
  /// In en, this message translates to:
  /// **'New branch'**
  String get vNewBranch;

  /// No description provided for @vBranchName.
  ///
  /// In en, this message translates to:
  /// **'Branch name'**
  String get vBranchName;

  /// No description provided for @vBranchFrom.
  ///
  /// In en, this message translates to:
  /// **'Created from {base}'**
  String vBranchFrom(String base);

  /// No description provided for @vCreate.
  ///
  /// In en, this message translates to:
  /// **'Create'**
  String get vCreate;

  /// No description provided for @vBranchCreated.
  ///
  /// In en, this message translates to:
  /// **'Created {name}'**
  String vBranchCreated(String name);

  /// No description provided for @vUpdateBranch.
  ///
  /// In en, this message translates to:
  /// **'Update (fast-forward)'**
  String get vUpdateBranch;

  /// No description provided for @vUpdated.
  ///
  /// In en, this message translates to:
  /// **'Updated'**
  String get vUpdated;

  /// No description provided for @vDeleteBranch.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get vDeleteBranch;

  /// No description provided for @vUpstreamGone.
  ///
  /// In en, this message translates to:
  /// **'upstream gone'**
  String get vUpstreamGone;

  /// No description provided for @vPushAction.
  ///
  /// In en, this message translates to:
  /// **'Push...'**
  String get vPushAction;

  /// No description provided for @vPushTitle.
  ///
  /// In en, this message translates to:
  /// **'Push {branch}'**
  String vPushTitle(String branch);

  /// No description provided for @vPushTarget.
  ///
  /// In en, this message translates to:
  /// **'To {target}'**
  String vPushTarget(String target);

  /// No description provided for @vPushOutgoing.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =0{Nothing new to send} =1{1 commit to send} other{{count} commits to send}}'**
  String vPushOutgoing(int count);

  /// No description provided for @vPushNewBranch.
  ///
  /// In en, this message translates to:
  /// **'Creates a new branch on the remote.'**
  String get vPushNewBranch;

  /// No description provided for @vAndMore.
  ///
  /// In en, this message translates to:
  /// **'and more...'**
  String get vAndMore;

  /// No description provided for @vPushed.
  ///
  /// In en, this message translates to:
  /// **'Pushed'**
  String get vPushed;

  /// No description provided for @vRunNoConfigs.
  ///
  /// In en, this message translates to:
  /// **'No run configuration for this project. Create one on the computer.'**
  String get vRunNoConfigs;

  /// No description provided for @vRunConfig.
  ///
  /// In en, this message translates to:
  /// **'Configuration'**
  String get vRunConfig;

  /// No description provided for @vRunDevice.
  ///
  /// In en, this message translates to:
  /// **'Device'**
  String get vRunDevice;

  /// No description provided for @vRunStart.
  ///
  /// In en, this message translates to:
  /// **'Run'**
  String get vRunStart;

  /// No description provided for @vRunHotReload.
  ///
  /// In en, this message translates to:
  /// **'Hot reload'**
  String get vRunHotReload;

  /// No description provided for @vRunRestart.
  ///
  /// In en, this message translates to:
  /// **'Restart'**
  String get vRunRestart;

  /// No description provided for @vRunStop.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get vRunStop;

  /// No description provided for @vRunNoLog.
  ///
  /// In en, this message translates to:
  /// **'No log yet'**
  String get vRunNoLog;

  /// No description provided for @pushFixedApkTitle.
  ///
  /// In en, this message translates to:
  /// **'APK ready to install'**
  String get pushFixedApkTitle;

  /// No description provided for @pushFixedApkBody.
  ///
  /// In en, this message translates to:
  /// **'Tap to download it on this Wi-Fi.'**
  String get pushFixedApkBody;

  /// No description provided for @pushActionInstall.
  ///
  /// In en, this message translates to:
  /// **'Download and install'**
  String get pushActionInstall;

  /// No description provided for @apkTitle.
  ///
  /// In en, this message translates to:
  /// **'Install build'**
  String get apkTitle;

  /// No description provided for @apkReady.
  ///
  /// In en, this message translates to:
  /// **'Download this build over the same Wi-Fi and open the installer.'**
  String get apkReady;

  /// No description provided for @apkStart.
  ///
  /// In en, this message translates to:
  /// **'Download and install'**
  String get apkStart;

  /// No description provided for @apkDownloading.
  ///
  /// In en, this message translates to:
  /// **'Downloading'**
  String get apkDownloading;

  /// No description provided for @apkDownloadingPercent.
  ///
  /// In en, this message translates to:
  /// **'Downloading {percent}%'**
  String apkDownloadingPercent(int percent);

  /// No description provided for @apkVerifying.
  ///
  /// In en, this message translates to:
  /// **'Checking SHA-256'**
  String get apkVerifying;

  /// No description provided for @apkInstalling.
  ///
  /// In en, this message translates to:
  /// **'Opening the installer'**
  String get apkInstalling;

  /// No description provided for @apkStarted.
  ///
  /// In en, this message translates to:
  /// **'Installer opened. Confirm there to finish.'**
  String get apkStarted;

  /// No description provided for @apkNeedPermission.
  ///
  /// In en, this message translates to:
  /// **'Allow Orrery Remote to install unknown apps, then come back here.'**
  String get apkNeedPermission;

  /// No description provided for @apkOpenSettings.
  ///
  /// In en, this message translates to:
  /// **'Open settings'**
  String get apkOpenSettings;

  /// No description provided for @apkRetry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get apkRetry;

  /// No description provided for @apkCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get apkCancel;

  /// No description provided for @apkClose.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get apkClose;

  /// No description provided for @apkErrExpired.
  ///
  /// In en, this message translates to:
  /// **'This link expired. Send the build again from the computer.'**
  String get apkErrExpired;

  /// No description provided for @apkErrLan.
  ///
  /// In en, this message translates to:
  /// **'Join the same Wi-Fi as the computer to download.'**
  String get apkErrLan;

  /// No description provided for @apkErrInterrupted.
  ///
  /// In en, this message translates to:
  /// **'The download was interrupted. Try again.'**
  String get apkErrInterrupted;

  /// No description provided for @apkErrSpace.
  ///
  /// In en, this message translates to:
  /// **'Not enough free space on this phone.'**
  String get apkErrSpace;

  /// No description provided for @apkErrSize.
  ///
  /// In en, this message translates to:
  /// **'The file size does not match the offer. Download stopped.'**
  String get apkErrSize;

  /// No description provided for @apkErrSha.
  ///
  /// In en, this message translates to:
  /// **'The file failed the SHA-256 check. It was deleted and not installed.'**
  String get apkErrSha;

  /// No description provided for @apkErrInstall.
  ///
  /// In en, this message translates to:
  /// **'Could not open the installer.'**
  String get apkErrInstall;

  /// No description provided for @apkErrInvalid.
  ///
  /// In en, this message translates to:
  /// **'This offer is not valid.'**
  String get apkErrInvalid;

  /// No description provided for @runLogTitle.
  ///
  /// In en, this message translates to:
  /// **'Log'**
  String get runLogTitle;

  /// No description provided for @runLogOpen.
  ///
  /// In en, this message translates to:
  /// **'Full log'**
  String get runLogOpen;

  /// No description provided for @runLogEmpty.
  ///
  /// In en, this message translates to:
  /// **'No log lines yet'**
  String get runLogEmpty;

  /// No description provided for @runLogUnsupported.
  ///
  /// In en, this message translates to:
  /// **'This computer does not serve the Run log. Update Orrery on the computer.'**
  String get runLogUnsupported;

  /// No description provided for @runLogGap.
  ///
  /// In en, this message translates to:
  /// **'Older lines were dropped'**
  String get runLogGap;

  /// No description provided for @runLogAll.
  ///
  /// In en, this message translates to:
  /// **'All'**
  String get runLogAll;

  /// No description provided for @runLogSendCrash.
  ///
  /// In en, this message translates to:
  /// **'Send crash to agent'**
  String get runLogSendCrash;

  /// No description provided for @runLogNoAgent.
  ///
  /// In en, this message translates to:
  /// **'No agent pane is open for this project'**
  String get runLogNoAgent;

  /// No description provided for @runLogPickAgent.
  ///
  /// In en, this message translates to:
  /// **'Send the crash to which agent?'**
  String get runLogPickAgent;

  /// No description provided for @runLogCrashPrompt.
  ///
  /// In en, this message translates to:
  /// **'The app crashed while running. Please read this crash log and fix the cause:'**
  String get runLogCrashPrompt;

  /// No description provided for @runLogCrashFilled.
  ///
  /// In en, this message translates to:
  /// **'Crash filled into the input box. Nothing was sent.'**
  String get runLogCrashFilled;

  /// No description provided for @lockReason.
  ///
  /// In en, this message translates to:
  /// **'Unlock Orrery Remote'**
  String get lockReason;

  /// No description provided for @lockTitle.
  ///
  /// In en, this message translates to:
  /// **'Orrery Remote is locked'**
  String get lockTitle;

  /// No description provided for @lockBody.
  ///
  /// In en, this message translates to:
  /// **'Verify with fingerprint, face or your phone\'s screen lock to continue.'**
  String get lockBody;

  /// No description provided for @lockUnlock.
  ///
  /// In en, this message translates to:
  /// **'Unlock'**
  String get lockUnlock;

  /// No description provided for @lockCancelled.
  ///
  /// In en, this message translates to:
  /// **'Verification was cancelled.'**
  String get lockCancelled;

  /// No description provided for @lockFailed.
  ///
  /// In en, this message translates to:
  /// **'Verification failed. Try again.'**
  String get lockFailed;

  /// No description provided for @lockNoCredentials.
  ///
  /// In en, this message translates to:
  /// **'This phone has no screen lock. Set a PIN, pattern, password or fingerprint in the system settings.'**
  String get lockNoCredentials;

  /// No description provided for @lockOpenSecurity.
  ///
  /// In en, this message translates to:
  /// **'Open security settings'**
  String get lockOpenSecurity;

  /// No description provided for @lockTurnOff.
  ///
  /// In en, this message translates to:
  /// **'Turn off app lock'**
  String get lockTurnOff;

  /// No description provided for @lockTurnOffTitle.
  ///
  /// In en, this message translates to:
  /// **'Turn off app lock?'**
  String get lockTurnOffTitle;

  /// No description provided for @lockTurnOffWarn.
  ///
  /// In en, this message translates to:
  /// **'Anyone who holds this phone can then open your sessions and terminals.'**
  String get lockTurnOffWarn;

  /// No description provided for @lockSettingsTitle.
  ///
  /// In en, this message translates to:
  /// **'App lock'**
  String get lockSettingsTitle;

  /// No description provided for @lockSwitch.
  ///
  /// In en, this message translates to:
  /// **'Require verification'**
  String get lockSwitch;

  /// No description provided for @lockSwitchHint.
  ///
  /// In en, this message translates to:
  /// **'Fingerprint, face or the phone screen lock.'**
  String get lockSwitchHint;

  /// No description provided for @lockAfter.
  ///
  /// In en, this message translates to:
  /// **'Ask again after'**
  String get lockAfter;

  /// No description provided for @lockEveryOpen.
  ///
  /// In en, this message translates to:
  /// **'Every time the app opens'**
  String get lockEveryOpen;

  /// No description provided for @lockMinutes15.
  ///
  /// In en, this message translates to:
  /// **'15 minutes'**
  String get lockMinutes15;

  /// No description provided for @lockHour1.
  ///
  /// In en, this message translates to:
  /// **'1 hour (default)'**
  String get lockHour1;

  /// No description provided for @lockHours4.
  ///
  /// In en, this message translates to:
  /// **'4 hours'**
  String get lockHours4;

  /// No description provided for @lockSaveFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not save the setting.'**
  String get lockSaveFailed;

  /// No description provided for @homeTitle.
  ///
  /// In en, this message translates to:
  /// **'My computers'**
  String get homeTitle;

  /// No description provided for @homeConnected.
  ///
  /// In en, this message translates to:
  /// **'Connected'**
  String get homeConnected;

  /// No description provided for @homeDuplicates.
  ///
  /// In en, this message translates to:
  /// **'Same name'**
  String get homeDuplicates;

  /// No description provided for @idleCount.
  ///
  /// In en, this message translates to:
  /// **'{count} idle'**
  String idleCount(int count);

  /// No description provided for @pairedOn.
  ///
  /// In en, this message translates to:
  /// **'Paired {date}'**
  String pairedOn(String date);

  /// No description provided for @cleanOld.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{Remove 1 old copy} other{Remove {count} old copies}}'**
  String cleanOld(int count);

  /// No description provided for @cleanOldTitle.
  ///
  /// In en, this message translates to:
  /// **'Remove old copies?'**
  String get cleanOldTitle;

  /// No description provided for @cleanOldBody.
  ///
  /// In en, this message translates to:
  /// **'This phone forgets {count} copies that share a name with a newer one. The newer one stays.'**
  String cleanOldBody(int count);

  /// No description provided for @cleanOldDone.
  ///
  /// In en, this message translates to:
  /// **'Old copies removed.'**
  String get cleanOldDone;

  /// No description provided for @pairNewMachine.
  ///
  /// In en, this message translates to:
  /// **'Pair a new computer'**
  String get pairNewMachine;

  /// No description provided for @enterCodeManual.
  ///
  /// In en, this message translates to:
  /// **'Enter code manually'**
  String get enterCodeManual;

  /// No description provided for @pairTabScan.
  ///
  /// In en, this message translates to:
  /// **'Scan QR'**
  String get pairTabScan;

  /// No description provided for @pairTabCode.
  ///
  /// In en, this message translates to:
  /// **'Enter code'**
  String get pairTabCode;

  /// No description provided for @pairScanTitle.
  ///
  /// In en, this message translates to:
  /// **'Point the camera at the QR code'**
  String get pairScanTitle;

  /// No description provided for @pairE2eTitle.
  ///
  /// In en, this message translates to:
  /// **'End-to-end encrypted'**
  String get pairE2eTitle;

  /// No description provided for @pairE2eBody.
  ///
  /// In en, this message translates to:
  /// **'This phone and the computer share a Noise key. The relay only carries encrypted bytes.'**
  String get pairE2eBody;

  /// No description provided for @pairCodeLabel.
  ///
  /// In en, this message translates to:
  /// **'Pairing code from the computer'**
  String get pairCodeLabel;

  /// No description provided for @pairCodeField.
  ///
  /// In en, this message translates to:
  /// **'Pairing code'**
  String get pairCodeField;

  /// No description provided for @pairCodeSubmit.
  ///
  /// In en, this message translates to:
  /// **'Pair'**
  String get pairCodeSubmit;

  /// No description provided for @chipWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting for you'**
  String get chipWaiting;

  /// No description provided for @monFilterAll.
  ///
  /// In en, this message translates to:
  /// **'All {count}'**
  String monFilterAll(int count);

  /// No description provided for @monFilterRunning.
  ///
  /// In en, this message translates to:
  /// **'Running {count}'**
  String monFilterRunning(int count);

  /// No description provided for @monFilterWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting {count}'**
  String monFilterWaiting(int count);

  /// No description provided for @monFilterIdle.
  ///
  /// In en, this message translates to:
  /// **'Idle {count}'**
  String monFilterIdle(int count);

  /// No description provided for @monFilterEmpty.
  ///
  /// In en, this message translates to:
  /// **'No session in this filter'**
  String get monFilterEmpty;

  /// No description provided for @viewModeToCompact.
  ///
  /// In en, this message translates to:
  /// **'Group by state'**
  String get viewModeToCompact;

  /// No description provided for @viewModeToCards.
  ///
  /// In en, this message translates to:
  /// **'Show as cards'**
  String get viewModeToCards;

  /// No description provided for @viewModeToGrid.
  ///
  /// In en, this message translates to:
  /// **'Show all panes in a grid'**
  String get viewModeToGrid;

  /// No description provided for @viewModeToSingle.
  ///
  /// In en, this message translates to:
  /// **'Show one pane at a time'**
  String get viewModeToSingle;

  /// No description provided for @detailSubagents.
  ///
  /// In en, this message translates to:
  /// **'Sub-agents'**
  String get detailSubagents;

  /// No description provided for @detailStarted.
  ///
  /// In en, this message translates to:
  /// **'Since {time}'**
  String detailStarted(String time);

  /// No description provided for @detailOpenTerminal.
  ///
  /// In en, this message translates to:
  /// **'Open terminal'**
  String get detailOpenTerminal;

  /// No description provided for @detailNotInWorkspace.
  ///
  /// In en, this message translates to:
  /// **'This session is not open in the Workspace'**
  String get detailNotInWorkspace;

  /// No description provided for @detailTool.
  ///
  /// In en, this message translates to:
  /// **'Running tool'**
  String get detailTool;

  /// No description provided for @detailWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting for'**
  String get detailWaiting;

  /// No description provided for @detailContext.
  ///
  /// In en, this message translates to:
  /// **'Context'**
  String get detailContext;

  /// No description provided for @detailNoSubagents.
  ///
  /// In en, this message translates to:
  /// **'No sub-agents'**
  String get detailNoSubagents;

  /// No description provided for @wsTitle.
  ///
  /// In en, this message translates to:
  /// **'Workspace'**
  String get wsTitle;

  /// No description provided for @wsOpenFull.
  ///
  /// In en, this message translates to:
  /// **'Open full screen'**
  String get wsOpenFull;

  /// No description provided for @wsPaneHint.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 pane in this tab} other{{count} panes in this tab}}, swipe to switch'**
  String wsPaneHint(int count);

  /// No description provided for @wsNoTabs.
  ///
  /// In en, this message translates to:
  /// **'No tab open'**
  String get wsNoTabs;

  /// No description provided for @wsAllTabs.
  ///
  /// In en, this message translates to:
  /// **'All'**
  String get wsAllTabs;

  /// No description provided for @paneSheetTitle.
  ///
  /// In en, this message translates to:
  /// **'Panes in tab {tab}'**
  String paneSheetTitle(String tab);

  /// No description provided for @paneSheetOpen.
  ///
  /// In en, this message translates to:
  /// **'Switch pane'**
  String get paneSheetOpen;

  /// No description provided for @diffAdded.
  ///
  /// In en, this message translates to:
  /// **'{count} added'**
  String diffAdded(int count);

  /// No description provided for @diffRemoved.
  ///
  /// In en, this message translates to:
  /// **'{count} removed'**
  String diffRemoved(int count);

  /// No description provided for @fileLines.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 line} other{{count} lines}}'**
  String fileLines(int count);

  /// No description provided for @fileReadOnly.
  ///
  /// In en, this message translates to:
  /// **'read only'**
  String get fileReadOnly;

  /// No description provided for @fileEditing.
  ///
  /// In en, this message translates to:
  /// **'editing'**
  String get fileEditing;

  /// No description provided for @fileUnsaved.
  ///
  /// In en, this message translates to:
  /// **'Unsaved'**
  String get fileUnsaved;

  /// No description provided for @navSettings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get navSettings;

  /// No description provided for @settingsTitle.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settingsTitle;

  /// No description provided for @settingsSecurity.
  ///
  /// In en, this message translates to:
  /// **'Security'**
  String get settingsSecurity;

  /// No description provided for @settingsAppearance.
  ///
  /// In en, this message translates to:
  /// **'Appearance'**
  String get settingsAppearance;

  /// No description provided for @settingsLanguage.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get settingsLanguage;

  /// No description provided for @settingsTheme.
  ///
  /// In en, this message translates to:
  /// **'Theme'**
  String get settingsTheme;

  /// No description provided for @settingsFollowsMachine.
  ///
  /// In en, this message translates to:
  /// **'Follows the computer'**
  String get settingsFollowsMachine;

  /// No description provided for @switchMachineTitle.
  ///
  /// In en, this message translates to:
  /// **'Switch computer'**
  String get switchMachineTitle;

  /// No description provided for @switchMachineTooltip.
  ///
  /// In en, this message translates to:
  /// **'Switch computer'**
  String get switchMachineTooltip;

  /// No description provided for @switchMachineCurrent.
  ///
  /// In en, this message translates to:
  /// **'Current'**
  String get switchMachineCurrent;

  /// No description provided for @settingsFollowDesktop.
  ///
  /// In en, this message translates to:
  /// **'Follow the computer'**
  String get settingsFollowDesktop;

  /// No description provided for @settingsFollowDesktopHint.
  ///
  /// In en, this message translates to:
  /// **'Use the theme and language of the computer you are viewing. Off keeps the phone own settings.'**
  String get settingsFollowDesktopHint;

  /// No description provided for @settingsFollowsPhone.
  ///
  /// In en, this message translates to:
  /// **'Phone default'**
  String get settingsFollowsPhone;

  /// No description provided for @allWaitingStrip.
  ///
  /// In en, this message translates to:
  /// **'{count} waiting on you'**
  String allWaitingStrip(int count);

  /// No description provided for @allInboxTitle.
  ///
  /// In en, this message translates to:
  /// **'Waiting on you'**
  String get allInboxTitle;

  /// No description provided for @allInboxStale.
  ///
  /// In en, this message translates to:
  /// **'Old data, open the pane to refresh'**
  String get allInboxStale;

  /// No description provided for @allInboxOpenPane.
  ///
  /// In en, this message translates to:
  /// **'Open pane'**
  String get allInboxOpenPane;

  /// No description provided for @allInboxMore.
  ///
  /// In en, this message translates to:
  /// **'Show more'**
  String get allInboxMore;

  /// No description provided for @allInboxLess.
  ///
  /// In en, this message translates to:
  /// **'Show less'**
  String get allInboxLess;

  /// No description provided for @settingsAbout.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get settingsAbout;

  /// No description provided for @settingsAppName.
  ///
  /// In en, this message translates to:
  /// **'Orrery Remote'**
  String get settingsAppName;

  /// No description provided for @settingsAppHint.
  ///
  /// In en, this message translates to:
  /// **'Remote for the Orrery app on your computer'**
  String get settingsAppHint;

  /// No description provided for @settingsMachine.
  ///
  /// In en, this message translates to:
  /// **'Connected computer'**
  String get settingsMachine;

  /// No description provided for @lockShortEvery.
  ///
  /// In en, this message translates to:
  /// **'Always'**
  String get lockShortEvery;

  /// No description provided for @lockShortMinutes15.
  ///
  /// In en, this message translates to:
  /// **'15 min'**
  String get lockShortMinutes15;

  /// No description provided for @lockShortHour1.
  ///
  /// In en, this message translates to:
  /// **'1 hour'**
  String get lockShortHour1;

  /// No description provided for @lockShortHours4.
  ///
  /// In en, this message translates to:
  /// **'4 hours'**
  String get lockShortHours4;

  /// No description provided for @settingsPushHint.
  ///
  /// In en, this message translates to:
  /// **'Choose which events reach this phone. The computer sends them while the app is closed.'**
  String get settingsPushHint;

  /// No description provided for @actTitle.
  ///
  /// In en, this message translates to:
  /// **'Recent activity'**
  String get actTitle;

  /// No description provided for @actEmpty.
  ///
  /// In en, this message translates to:
  /// **'No activity yet'**
  String get actEmpty;

  /// No description provided for @actStarted.
  ///
  /// In en, this message translates to:
  /// **'Session started'**
  String get actStarted;

  /// No description provided for @actEnded.
  ///
  /// In en, this message translates to:
  /// **'Session ended'**
  String get actEnded;

  /// No description provided for @actRenamed.
  ///
  /// In en, this message translates to:
  /// **'Renamed'**
  String get actRenamed;

  /// No description provided for @actStatus.
  ///
  /// In en, this message translates to:
  /// **'Status changed'**
  String get actStatus;

  /// No description provided for @actCleared.
  ///
  /// In en, this message translates to:
  /// **'Context cleared'**
  String get actCleared;

  /// No description provided for @actCompacted.
  ///
  /// In en, this message translates to:
  /// **'Compacted'**
  String get actCompacted;

  /// No description provided for @actAgentStarted.
  ///
  /// In en, this message translates to:
  /// **'Sub-agent started'**
  String get actAgentStarted;

  /// No description provided for @actAgentDone.
  ///
  /// In en, this message translates to:
  /// **'Sub-agent finished'**
  String get actAgentDone;

  /// No description provided for @actAgentFailed.
  ///
  /// In en, this message translates to:
  /// **'Sub-agent failed'**
  String get actAgentFailed;

  /// No description provided for @actAgentCancelled.
  ///
  /// In en, this message translates to:
  /// **'Sub-agent cancelled'**
  String get actAgentCancelled;

  /// No description provided for @actTool.
  ///
  /// In en, this message translates to:
  /// **'Tool'**
  String get actTool;

  /// No description provided for @actToolFailed.
  ///
  /// In en, this message translates to:
  /// **'Tool failed'**
  String get actToolFailed;

  /// No description provided for @actTurnStarted.
  ///
  /// In en, this message translates to:
  /// **'Turn started'**
  String get actTurnStarted;

  /// No description provided for @actTurnDone.
  ///
  /// In en, this message translates to:
  /// **'Turn finished'**
  String get actTurnDone;

  /// No description provided for @actTurnFailed.
  ///
  /// In en, this message translates to:
  /// **'Turn failed'**
  String get actTurnFailed;

  /// No description provided for @actTurnStopped.
  ///
  /// In en, this message translates to:
  /// **'Turn interrupted'**
  String get actTurnStopped;

  /// No description provided for @actSensitive.
  ///
  /// In en, this message translates to:
  /// **'Sensitive action'**
  String get actSensitive;

  /// No description provided for @pushGroupWaiting.
  ///
  /// In en, this message translates to:
  /// **'Session waiting for you'**
  String get pushGroupWaiting;

  /// No description provided for @pushGroupDone.
  ///
  /// In en, this message translates to:
  /// **'Session finished'**
  String get pushGroupDone;

  /// No description provided for @pushGroupError.
  ///
  /// In en, this message translates to:
  /// **'Error or unexpected exit'**
  String get pushGroupError;

  /// No description provided for @pushPauseTitle.
  ///
  /// In en, this message translates to:
  /// **'Pause notifications for 1 hour?'**
  String get pushPauseTitle;

  /// No description provided for @pushPauseBody.
  ///
  /// In en, this message translates to:
  /// **'You will not get alerts from your computers for the next hour.'**
  String get pushPauseBody;

  /// No description provided for @pushPauseAction.
  ///
  /// In en, this message translates to:
  /// **'Pause'**
  String get pushPauseAction;

  /// No description provided for @pushPauseCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get pushPauseCancel;

  /// No description provided for @pushPausedTitle.
  ///
  /// In en, this message translates to:
  /// **'Notifications paused until {time}'**
  String pushPausedTitle(String time);

  /// No description provided for @pushResumeBody.
  ///
  /// In en, this message translates to:
  /// **'Turn them back on now?'**
  String get pushResumeBody;

  /// No description provided for @pushResumeAction.
  ///
  /// In en, this message translates to:
  /// **'Turn on'**
  String get pushResumeAction;

  /// No description provided for @settingsThemeSystem.
  ///
  /// In en, this message translates to:
  /// **'Follows the phone'**
  String get settingsThemeSystem;

  /// No description provided for @settingsThemeLight.
  ///
  /// In en, this message translates to:
  /// **'Light'**
  String get settingsThemeLight;

  /// No description provided for @settingsThemeDark.
  ///
  /// In en, this message translates to:
  /// **'Dark'**
  String get settingsThemeDark;

  /// No description provided for @durationLessThanMinute.
  ///
  /// In en, this message translates to:
  /// **'<1m'**
  String get durationLessThanMinute;

  /// No description provided for @durationSeconds.
  ///
  /// In en, this message translates to:
  /// **'{n}s'**
  String durationSeconds(int n);

  /// No description provided for @durationMinutes.
  ///
  /// In en, this message translates to:
  /// **'{n}m'**
  String durationMinutes(int n);

  /// No description provided for @durationHours.
  ///
  /// In en, this message translates to:
  /// **'{n}h'**
  String durationHours(int n);

  /// No description provided for @durationDays.
  ///
  /// In en, this message translates to:
  /// **'{n}d'**
  String durationDays(int n);

  /// No description provided for @chatInbox.
  ///
  /// In en, this message translates to:
  /// **'Inbox'**
  String get chatInbox;

  /// No description provided for @chatWaitingGroup.
  ///
  /// In en, this message translates to:
  /// **'Waiting for you, {n}'**
  String chatWaitingGroup(int n);

  /// No description provided for @chatRecentGroup.
  ///
  /// In en, this message translates to:
  /// **'Recent'**
  String get chatRecentGroup;

  /// No description provided for @chatNoSessions.
  ///
  /// In en, this message translates to:
  /// **'No sessions yet.'**
  String get chatNoSessions;

  /// No description provided for @chatNoMatch.
  ///
  /// In en, this message translates to:
  /// **'No session matches.'**
  String get chatNoMatch;

  /// No description provided for @chatSearch.
  ///
  /// In en, this message translates to:
  /// **'Search'**
  String get chatSearch;

  /// No description provided for @chatSearchHint.
  ///
  /// In en, this message translates to:
  /// **'Search sessions'**
  String get chatSearchHint;

  /// No description provided for @chatMoreTitle.
  ///
  /// In en, this message translates to:
  /// **'More'**
  String get chatMoreTitle;

  /// No description provided for @chatNewSession.
  ///
  /// In en, this message translates to:
  /// **'New session'**
  String get chatNewSession;

  /// No description provided for @chatNewShell.
  ///
  /// In en, this message translates to:
  /// **'New shell'**
  String get chatNewShell;

  /// No description provided for @chatNewAdvanced.
  ///
  /// In en, this message translates to:
  /// **'More options'**
  String get chatNewAdvanced;

  /// No description provided for @chatWhere.
  ///
  /// In en, this message translates to:
  /// **'In'**
  String get chatWhere;

  /// No description provided for @chatTools.
  ///
  /// In en, this message translates to:
  /// **'Files, git, run'**
  String get chatTools;

  /// No description provided for @chatPaneActions.
  ///
  /// In en, this message translates to:
  /// **'Pane'**
  String get chatPaneActions;

  /// No description provided for @chatSession.
  ///
  /// In en, this message translates to:
  /// **'Session'**
  String get chatSession;

  /// No description provided for @chatPlus.
  ///
  /// In en, this message translates to:
  /// **'Add'**
  String get chatPlus;

  /// No description provided for @chatViewTerminal.
  ///
  /// In en, this message translates to:
  /// **'View terminal'**
  String get chatViewTerminal;

  /// No description provided for @chatViewChat.
  ///
  /// In en, this message translates to:
  /// **'View chat'**
  String get chatViewChat;

  /// No description provided for @chatOpenTerminal.
  ///
  /// In en, this message translates to:
  /// **'open terminal'**
  String get chatOpenTerminal;

  /// No description provided for @chatGone.
  ///
  /// In en, this message translates to:
  /// **'This session is closed.'**
  String get chatGone;

  /// No description provided for @chatHello.
  ///
  /// In en, this message translates to:
  /// **'Hello'**
  String get chatHello;

  /// No description provided for @chatAgentAt.
  ///
  /// In en, this message translates to:
  /// **'{agent} in {project}'**
  String chatAgentAt(String agent, String project);

  /// No description provided for @chatMessage.
  ///
  /// In en, this message translates to:
  /// **'Message {agent}'**
  String chatMessage(String agent);

  /// No description provided for @chatReplyTo.
  ///
  /// In en, this message translates to:
  /// **'Reply to {agent}'**
  String chatReplyTo(String agent);

  /// No description provided for @chatChipSummary.
  ///
  /// In en, this message translates to:
  /// **'Sum up the project'**
  String get chatChipSummary;

  /// No description provided for @chatChipTest.
  ///
  /// In en, this message translates to:
  /// **'Run the tests'**
  String get chatChipTest;

  /// No description provided for @chatChipGit.
  ///
  /// In en, this message translates to:
  /// **'Show git status'**
  String get chatChipGit;

  /// No description provided for @chatChipTypecheck.
  ///
  /// In en, this message translates to:
  /// **'Fix typecheck errors'**
  String get chatChipTypecheck;

  /// No description provided for @chatSend.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get chatSend;

  /// No description provided for @chatStop.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get chatStop;

  /// No description provided for @chatStopped.
  ///
  /// In en, this message translates to:
  /// **'Esc sent'**
  String get chatStopped;

  /// No description provided for @chatUnsent.
  ///
  /// In en, this message translates to:
  /// **'Not sent'**
  String get chatUnsent;

  /// No description provided for @chatResend.
  ///
  /// In en, this message translates to:
  /// **'Send again'**
  String get chatResend;

  /// No description provided for @chatOlder.
  ///
  /// In en, this message translates to:
  /// **'Load older'**
  String get chatOlder;

  /// No description provided for @chatWorking.
  ///
  /// In en, this message translates to:
  /// **'Working'**
  String get chatWorking;

  /// No description provided for @chatCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get chatCopy;

  /// No description provided for @chatCopied.
  ///
  /// In en, this message translates to:
  /// **'Copied'**
  String get chatCopied;

  /// No description provided for @chatCutMore.
  ///
  /// In en, this message translates to:
  /// **'Full text in the terminal'**
  String get chatCutMore;

  /// No description provided for @chatMore.
  ///
  /// In en, this message translates to:
  /// **'{n} more'**
  String chatMore(int n);

  /// No description provided for @chatMoreFiles.
  ///
  /// In en, this message translates to:
  /// **'{n} more files'**
  String chatMoreFiles(int n);

  /// No description provided for @chatFilesEdited.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Edited 1 file} other{Edited {n} files}}'**
  String chatFilesEdited(int n);

  /// No description provided for @chatVerbEdit.
  ///
  /// In en, this message translates to:
  /// **'Edit'**
  String get chatVerbEdit;

  /// No description provided for @chatVerbRun.
  ///
  /// In en, this message translates to:
  /// **'Run'**
  String get chatVerbRun;

  /// No description provided for @chatVerbRead.
  ///
  /// In en, this message translates to:
  /// **'Read'**
  String get chatVerbRead;

  /// No description provided for @chatVerbSearch.
  ///
  /// In en, this message translates to:
  /// **'Search'**
  String get chatVerbSearch;

  /// No description provided for @chatVerbWeb.
  ///
  /// In en, this message translates to:
  /// **'Web'**
  String get chatVerbWeb;

  /// No description provided for @chatVerbAgent.
  ///
  /// In en, this message translates to:
  /// **'Agent'**
  String get chatVerbAgent;

  /// No description provided for @chatLiveEdit.
  ///
  /// In en, this message translates to:
  /// **'Editing'**
  String get chatLiveEdit;

  /// No description provided for @chatLiveRun.
  ///
  /// In en, this message translates to:
  /// **'Running'**
  String get chatLiveRun;

  /// No description provided for @chatLiveRead.
  ///
  /// In en, this message translates to:
  /// **'Reading'**
  String get chatLiveRead;

  /// No description provided for @chatLiveSearch.
  ///
  /// In en, this message translates to:
  /// **'Searching'**
  String get chatLiveSearch;

  /// No description provided for @chatLiveWeb.
  ///
  /// In en, this message translates to:
  /// **'Browsing'**
  String get chatLiveWeb;

  /// No description provided for @chatLiveAgent.
  ///
  /// In en, this message translates to:
  /// **'Running an agent'**
  String get chatLiveAgent;

  /// No description provided for @chatSumEdit.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{edited 1 time} other{edited {n} times}}'**
  String chatSumEdit(int n);

  /// No description provided for @chatSumRun.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{ran 1 command} other{ran {n} commands}}'**
  String chatSumRun(int n);

  /// No description provided for @chatSumRead.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{read 1 file} other{read {n} files}}'**
  String chatSumRead(int n);

  /// No description provided for @chatSumSearch.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{searched 1 time} other{searched {n} times}}'**
  String chatSumSearch(int n);

  /// No description provided for @chatSumWeb.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 web lookup} other{{n} web lookups}}'**
  String chatSumWeb(int n);

  /// No description provided for @chatSumAgent.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 agent} other{{n} agents}}'**
  String chatSumAgent(int n);

  /// No description provided for @chatSumOther.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 other tool} other{{n} other tools}}'**
  String chatSumOther(int n);

  /// No description provided for @chatSumNone.
  ///
  /// In en, this message translates to:
  /// **'Tools'**
  String get chatSumNone;

  /// No description provided for @chatSysStop.
  ///
  /// In en, this message translates to:
  /// **'Stopped'**
  String get chatSysStop;

  /// No description provided for @chatSysError.
  ///
  /// In en, this message translates to:
  /// **'API error'**
  String get chatSysError;

  /// No description provided for @chatSysLimit.
  ///
  /// In en, this message translates to:
  /// **'Hit the limit'**
  String get chatSysLimit;

  /// No description provided for @chatSysCompact.
  ///
  /// In en, this message translates to:
  /// **'Compacted'**
  String get chatSysCompact;

  /// No description provided for @chatAskPermission.
  ///
  /// In en, this message translates to:
  /// **'Allow this?'**
  String get chatAskPermission;

  /// No description provided for @chatAskChoose.
  ///
  /// In en, this message translates to:
  /// **'Pick one'**
  String get chatAskChoose;

  /// No description provided for @chatPicked.
  ///
  /// In en, this message translates to:
  /// **'Picked {label}'**
  String chatPicked(String label);

  /// No description provided for @chatSent.
  ///
  /// In en, this message translates to:
  /// **'Sent {label}'**
  String chatSent(String label);

  /// No description provided for @chatUndo.
  ///
  /// In en, this message translates to:
  /// **'Undo'**
  String get chatUndo;

  /// No description provided for @chatReconnecting.
  ///
  /// In en, this message translates to:
  /// **'Reconnecting'**
  String get chatReconnecting;

  /// No description provided for @chatReconnectingQueued.
  ///
  /// In en, this message translates to:
  /// **'Reconnecting, {n} bytes not sent'**
  String chatReconnectingQueued(int n);

  /// No description provided for @chatRejoined.
  ///
  /// In en, this message translates to:
  /// **'Reconnected'**
  String get chatRejoined;

  /// No description provided for @chatOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline'**
  String get chatOffline;

  /// No description provided for @chatQueued.
  ///
  /// In en, this message translates to:
  /// **'Not sent yet: {n} bytes'**
  String chatQueued(int n);

  /// No description provided for @termUnsent.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 character not sent} other{{n} characters not sent}}'**
  String termUnsent(int n);

  /// No description provided for @termSendUnsent.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get termSendUnsent;

  /// No description provided for @termDropUnsent.
  ///
  /// In en, this message translates to:
  /// **'Drop'**
  String get termDropUnsent;

  /// No description provided for @chatSlow.
  ///
  /// In en, this message translates to:
  /// **'Slow {n} ms'**
  String chatSlow(int n);

  /// No description provided for @chatNoNet.
  ///
  /// In en, this message translates to:
  /// **'No network'**
  String get chatNoNet;

  /// No description provided for @chatContext.
  ///
  /// In en, this message translates to:
  /// **'Context {n}%'**
  String chatContext(int n);

  /// No description provided for @pairConfirmTitle.
  ///
  /// In en, this message translates to:
  /// **'Pair with {name}?'**
  String pairConfirmTitle(String name);

  /// No description provided for @pairConfirmSourceUsb.
  ///
  /// In en, this message translates to:
  /// **'Via USB cable'**
  String get pairConfirmSourceUsb;

  /// No description provided for @pairConfirmSourceDevice.
  ///
  /// In en, this message translates to:
  /// **'Via USB cable or an app on this phone'**
  String get pairConfirmSourceDevice;

  /// No description provided for @pairConfirmAddressUsb.
  ///
  /// In en, this message translates to:
  /// **'Over USB cable'**
  String get pairConfirmAddressUsb;

  /// No description provided for @pairConfirmSourceWeb.
  ///
  /// In en, this message translates to:
  /// **'Opened from a web page'**
  String get pairConfirmSourceWeb;

  /// No description provided for @pairConfirmAddress.
  ///
  /// In en, this message translates to:
  /// **'Address {ip}'**
  String pairConfirmAddress(String ip);

  /// No description provided for @pairConfirmAction.
  ///
  /// In en, this message translates to:
  /// **'Pair'**
  String get pairConfirmAction;

  /// No description provided for @pairInvalidCode.
  ///
  /// In en, this message translates to:
  /// **'Invalid pairing code'**
  String get pairInvalidCode;

  /// No description provided for @pairWrongNetwork.
  ///
  /// In en, this message translates to:
  /// **'This code is not on the current Wi-Fi network'**
  String get pairWrongNetwork;

  /// No description provided for @clipSendTitle.
  ///
  /// In en, this message translates to:
  /// **'Send clipboard to computer'**
  String get clipSendTitle;

  /// No description provided for @clipSendHint.
  ///
  /// In en, this message translates to:
  /// **'Copies the text you copied on this phone into the computer clipboard, only when you tap'**
  String get clipSendHint;

  /// No description provided for @clipSent.
  ///
  /// In en, this message translates to:
  /// **'Sent to the computer clipboard'**
  String get clipSent;

  /// No description provided for @clipEmpty.
  ///
  /// In en, this message translates to:
  /// **'The phone clipboard has no text'**
  String get clipEmpty;

  /// No description provided for @clipTooLarge.
  ///
  /// In en, this message translates to:
  /// **'The text is over 64 KB'**
  String get clipTooLarge;

  /// No description provided for @clipSecret.
  ///
  /// In en, this message translates to:
  /// **'Looks like a secret, blocked'**
  String get clipSecret;

  /// No description provided for @clipDenied.
  ///
  /// In en, this message translates to:
  /// **'The computer does not allow remote control'**
  String get clipDenied;

  /// No description provided for @clipFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not send the clipboard'**
  String get clipFailed;

  /// No description provided for @clipReceived.
  ///
  /// In en, this message translates to:
  /// **'Copied the computer clipboard to this phone'**
  String get clipReceived;

  /// No description provided for @mediaPhoto.
  ///
  /// In en, this message translates to:
  /// **'Add a photo'**
  String get mediaPhoto;

  /// No description provided for @mediaTakePhoto.
  ///
  /// In en, this message translates to:
  /// **'Take a photo'**
  String get mediaTakePhoto;

  /// No description provided for @mediaChoosePhoto.
  ///
  /// In en, this message translates to:
  /// **'Choose from gallery'**
  String get mediaChoosePhoto;

  /// No description provided for @mediaSending.
  ///
  /// In en, this message translates to:
  /// **'Sending the photo...'**
  String get mediaSending;

  /// No description provided for @mediaSent.
  ///
  /// In en, this message translates to:
  /// **'Photo saved in the project, path added to the message'**
  String get mediaSent;

  /// No description provided for @mediaMicHold.
  ///
  /// In en, this message translates to:
  /// **'Hold to speak'**
  String get mediaMicHold;

  /// No description provided for @mediaMicHint.
  ///
  /// In en, this message translates to:
  /// **'Hold the mic button and speak. The text goes into the box, nothing is sent.'**
  String get mediaMicHint;

  /// No description provided for @mediaMicListening.
  ///
  /// In en, this message translates to:
  /// **'Listening...'**
  String get mediaMicListening;

  /// No description provided for @mediaMicDenied.
  ///
  /// In en, this message translates to:
  /// **'Microphone access is off. Allow it in the phone settings.'**
  String get mediaMicDenied;

  /// No description provided for @mediaMicUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Speech recognition is not available on this phone'**
  String get mediaMicUnavailable;

  /// No description provided for @mediaMicRefused.
  ///
  /// In en, this message translates to:
  /// **'Online speech recognition was not allowed'**
  String get mediaMicRefused;

  /// No description provided for @mediaOnlineTitle.
  ///
  /// In en, this message translates to:
  /// **'Use online speech recognition?'**
  String get mediaOnlineTitle;

  /// No description provided for @mediaOnlineBody.
  ///
  /// In en, this message translates to:
  /// **'This phone has no offline speech pack for this language, so your voice would go to the speech service of your phone. You are asked only once.'**
  String get mediaOnlineBody;

  /// No description provided for @mediaOnlineAllow.
  ///
  /// In en, this message translates to:
  /// **'Allow'**
  String get mediaOnlineAllow;

  /// No description provided for @mediaCameraDenied.
  ///
  /// In en, this message translates to:
  /// **'Camera access is off. Allow it in the phone settings.'**
  String get mediaCameraDenied;

  /// No description provided for @mediaErrUnsupported.
  ///
  /// In en, this message translates to:
  /// **'This image format is not supported'**
  String get mediaErrUnsupported;

  /// No description provided for @mediaErrTooLarge.
  ///
  /// In en, this message translates to:
  /// **'The image is over 8 MB'**
  String get mediaErrTooLarge;

  /// No description provided for @mediaErrBusy.
  ///
  /// In en, this message translates to:
  /// **'A photo is already being sent'**
  String get mediaErrBusy;

  /// No description provided for @mediaErrOffline.
  ///
  /// In en, this message translates to:
  /// **'Lost the connection while sending. Try again.'**
  String get mediaErrOffline;

  /// No description provided for @mediaErrDenied.
  ///
  /// In en, this message translates to:
  /// **'The computer does not accept photos. Update Orrery on the computer and allow remote control.'**
  String get mediaErrDenied;

  /// No description provided for @mediaErrInterrupted.
  ///
  /// In en, this message translates to:
  /// **'The upload was interrupted. Try again.'**
  String get mediaErrInterrupted;

  /// No description provided for @mediaErrFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not send the photo'**
  String get mediaErrFailed;

  /// No description provided for @mediaIgnoreTitle.
  ///
  /// In en, this message translates to:
  /// **'Add .orrery/inbox/ to .gitignore?'**
  String get mediaIgnoreTitle;

  /// No description provided for @mediaIgnoreBody.
  ///
  /// In en, this message translates to:
  /// **'Photos are saved in the project folder .orrery/inbox/. Add it to .gitignore so they are not committed.'**
  String get mediaIgnoreBody;

  /// No description provided for @mediaIgnoreAdd.
  ///
  /// In en, this message translates to:
  /// **'Add'**
  String get mediaIgnoreAdd;

  /// No description provided for @mediaIgnoreSkip.
  ///
  /// In en, this message translates to:
  /// **'Not now'**
  String get mediaIgnoreSkip;

  /// No description provided for @mediaIgnoreDone.
  ///
  /// In en, this message translates to:
  /// **'.gitignore updated'**
  String get mediaIgnoreDone;

  /// No description provided for @mediaIgnoreAlready.
  ///
  /// In en, this message translates to:
  /// **'.gitignore already covers it'**
  String get mediaIgnoreAlready;

  /// No description provided for @queueTitle.
  ///
  /// In en, this message translates to:
  /// **'Answer one by one'**
  String get queueTitle;

  /// No description provided for @queueOpen.
  ///
  /// In en, this message translates to:
  /// **'Waiting for you ({n})'**
  String queueOpen(int n);

  /// No description provided for @queueCounter.
  ///
  /// In en, this message translates to:
  /// **'{i} / {n}'**
  String queueCounter(int i, int n);

  /// No description provided for @queueWaited.
  ///
  /// In en, this message translates to:
  /// **'Waiting {time}'**
  String queueWaited(String time);

  /// No description provided for @queueReplyHint.
  ///
  /// In en, this message translates to:
  /// **'Type your reply'**
  String get queueReplyHint;

  /// No description provided for @queueSend.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get queueSend;

  /// No description provided for @queueSkip.
  ///
  /// In en, this message translates to:
  /// **'Skip'**
  String get queueSkip;

  /// No description provided for @queueSnooze.
  ///
  /// In en, this message translates to:
  /// **'Snooze'**
  String get queueSnooze;

  /// No description provided for @queueSnoozeMinutes.
  ///
  /// In en, this message translates to:
  /// **'{n} minutes'**
  String queueSnoozeMinutes(int n);

  /// No description provided for @queueSnoozeHour.
  ///
  /// In en, this message translates to:
  /// **'1 hour'**
  String get queueSnoozeHour;

  /// No description provided for @queueSnoozed.
  ///
  /// In en, this message translates to:
  /// **'Snoozed for {n} minutes'**
  String queueSnoozed(int n);

  /// No description provided for @queueOpenPane.
  ///
  /// In en, this message translates to:
  /// **'Open pane'**
  String get queueOpenPane;

  /// No description provided for @queuePending.
  ///
  /// In en, this message translates to:
  /// **'Sending: {label}'**
  String queuePending(String label);

  /// No description provided for @queueSent.
  ///
  /// In en, this message translates to:
  /// **'Sent'**
  String get queueSent;

  /// No description provided for @queueStale.
  ///
  /// In en, this message translates to:
  /// **'The question changed'**
  String get queueStale;

  /// No description provided for @queueStaleReload.
  ///
  /// In en, this message translates to:
  /// **'Show the new question'**
  String get queueStaleReload;

  /// No description provided for @queueGone.
  ///
  /// In en, this message translates to:
  /// **'Answered on the computer'**
  String get queueGone;

  /// No description provided for @queueDone.
  ///
  /// In en, this message translates to:
  /// **'All done, nothing is waiting for you'**
  String get queueDone;

  /// No description provided for @queueSkippedCount.
  ///
  /// In en, this message translates to:
  /// **'Skipped {n}'**
  String queueSkippedCount(int n);

  /// No description provided for @queueReview.
  ///
  /// In en, this message translates to:
  /// **'Review skipped'**
  String get queueReview;

  /// No description provided for @queueBack.
  ///
  /// In en, this message translates to:
  /// **'Back'**
  String get queueBack;

  /// No description provided for @queueNoChoice.
  ///
  /// In en, this message translates to:
  /// **'Choose in the pane'**
  String get queueNoChoice;

  /// No description provided for @queueHint.
  ///
  /// In en, this message translates to:
  /// **'Swipe left to skip, right to snooze 15 minutes'**
  String get queueHint;

  /// No description provided for @queueHintSkip.
  ///
  /// In en, this message translates to:
  /// **'Swipe left to skip'**
  String get queueHintSkip;

  /// No description provided for @queueMore.
  ///
  /// In en, this message translates to:
  /// **'{n} more waiting'**
  String queueMore(int n);

  /// No description provided for @queueHide.
  ///
  /// In en, this message translates to:
  /// **'Hide'**
  String get queueHide;

  /// No description provided for @queueErrNotWaiting.
  ///
  /// In en, this message translates to:
  /// **'This pane is no longer waiting'**
  String get queueErrNotWaiting;

  /// No description provided for @queueErrUseMenu.
  ///
  /// In en, this message translates to:
  /// **'This question has choices now, open the pane'**
  String get queueErrUseMenu;

  /// No description provided for @promptsStrip.
  ///
  /// In en, this message translates to:
  /// **'Saved prompts'**
  String get promptsStrip;

  /// No description provided for @promptsAdd.
  ///
  /// In en, this message translates to:
  /// **'New prompt'**
  String get promptsAdd;

  /// No description provided for @promptsEditTitle.
  ///
  /// In en, this message translates to:
  /// **'Edit prompt'**
  String get promptsEditTitle;

  /// No description provided for @promptsEdit.
  ///
  /// In en, this message translates to:
  /// **'Edit'**
  String get promptsEdit;

  /// No description provided for @promptsDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get promptsDelete;

  /// No description provided for @promptsSave.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get promptsSave;

  /// No description provided for @promptsFieldTitle.
  ///
  /// In en, this message translates to:
  /// **'Title'**
  String get promptsFieldTitle;

  /// No description provided for @promptsFieldBody.
  ///
  /// In en, this message translates to:
  /// **'Prompt text'**
  String get promptsFieldBody;

  /// No description provided for @promptsScopeAll.
  ///
  /// In en, this message translates to:
  /// **'All projects'**
  String get promptsScopeAll;

  /// No description provided for @promptsScopeHere.
  ///
  /// In en, this message translates to:
  /// **'This project'**
  String get promptsScopeHere;

  /// No description provided for @promptsDeleteTitle.
  ///
  /// In en, this message translates to:
  /// **'Delete this prompt?'**
  String get promptsDeleteTitle;

  /// No description provided for @promptsDeleteBody.
  ///
  /// In en, this message translates to:
  /// **'It is removed on the computer too.'**
  String get promptsDeleteBody;

  /// No description provided for @promptsHidden.
  ///
  /// In en, this message translates to:
  /// **'{count} on the computer only'**
  String promptsHidden(int count);

  /// No description provided for @promptsMore.
  ///
  /// In en, this message translates to:
  /// **'{count} more on the computer'**
  String promptsMore(int count);

  /// No description provided for @promptsRetry.
  ///
  /// In en, this message translates to:
  /// **'Prompts did not load, tap to retry'**
  String get promptsRetry;

  /// No description provided for @promptsMissing.
  ///
  /// In en, this message translates to:
  /// **'Left as written: {names}'**
  String promptsMissing(String names);

  /// No description provided for @promptsTooLong.
  ///
  /// In en, this message translates to:
  /// **'Not enough room in the message box for this prompt'**
  String get promptsTooLong;

  /// No description provided for @promptsSaved.
  ///
  /// In en, this message translates to:
  /// **'Prompt saved'**
  String get promptsSaved;

  /// No description provided for @promptsDeleted.
  ///
  /// In en, this message translates to:
  /// **'Prompt deleted'**
  String get promptsDeleted;

  /// No description provided for @promptsErrSecret.
  ///
  /// In en, this message translates to:
  /// **'This looks like it holds a secret. Keep it on the computer.'**
  String get promptsErrSecret;

  /// No description provided for @promptsErrTitle.
  ///
  /// In en, this message translates to:
  /// **'The title is empty or longer than 80 characters'**
  String get promptsErrTitle;

  /// No description provided for @promptsErrBody.
  ///
  /// In en, this message translates to:
  /// **'The text is empty or longer than 4000 characters'**
  String get promptsErrBody;

  /// No description provided for @promptsErrFull.
  ///
  /// In en, this message translates to:
  /// **'The library is full (200 prompts)'**
  String get promptsErrFull;

  /// No description provided for @promptsErrNotFound.
  ///
  /// In en, this message translates to:
  /// **'This prompt is gone'**
  String get promptsErrNotFound;

  /// No description provided for @promptsErrIo.
  ///
  /// In en, this message translates to:
  /// **'The computer could not save it'**
  String get promptsErrIo;

  /// No description provided for @awayTitle.
  ///
  /// In en, this message translates to:
  /// **'Since {time} ({ago} ago)'**
  String awayTitle(String time, String ago);

  /// No description provided for @awayDone.
  ///
  /// In en, this message translates to:
  /// **'Done {n}'**
  String awayDone(int n);

  /// No description provided for @awayWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting for you {n}'**
  String awayWaiting(int n);

  /// No description provided for @awayFailed.
  ///
  /// In en, this message translates to:
  /// **'Failed {n}'**
  String awayFailed(int n);

  /// No description provided for @awayAgentsDone.
  ///
  /// In en, this message translates to:
  /// **'Sub-agents done {n}'**
  String awayAgentsDone(int n);

  /// No description provided for @awayAgentsFailed.
  ///
  /// In en, this message translates to:
  /// **'Sub-agents failed {n}'**
  String awayAgentsFailed(int n);

  /// No description provided for @awayCompact.
  ///
  /// In en, this message translates to:
  /// **'Compact {n}'**
  String awayCompact(int n);

  /// No description provided for @awaySeen.
  ///
  /// In en, this message translates to:
  /// **'Seen'**
  String get awaySeen;

  /// No description provided for @awayPartial.
  ///
  /// In en, this message translates to:
  /// **'Numbers may be incomplete'**
  String get awayPartial;

  /// No description provided for @queueMaybeSent.
  ///
  /// In en, this message translates to:
  /// **'It may have been sent. Send again only if it did not arrive.'**
  String get queueMaybeSent;

  /// No description provided for @connPhoneOffline.
  ///
  /// In en, this message translates to:
  /// **'{name}: this phone has no network.'**
  String connPhoneOffline(String name);

  /// No description provided for @connLinkDown.
  ///
  /// In en, this message translates to:
  /// **'{name}: {reason}'**
  String connLinkDown(String name, String reason);

  /// No description provided for @connUnreachable.
  ///
  /// In en, this message translates to:
  /// **'Cannot reach {name}.'**
  String connUnreachable(String name);

  /// No description provided for @connSilent.
  ///
  /// In en, this message translates to:
  /// **'{name} accepted the connection but is not answering commands. Open the Orrery window on that computer.'**
  String connSilent(String name);

  /// No description provided for @offlineRetryIn.
  ///
  /// In en, this message translates to:
  /// **'Reconnecting in {seconds}s, attempt {attempt}'**
  String offlineRetryIn(int seconds, int attempt);

  /// No description provided for @offlineReconnecting.
  ///
  /// In en, this message translates to:
  /// **'Reconnecting...'**
  String get offlineReconnecting;

  /// No description provided for @offlineDataAge.
  ///
  /// In en, this message translates to:
  /// **'Data is {age} old'**
  String offlineDataAge(String age);

  /// No description provided for @pushTitleWithMachine.
  ///
  /// In en, this message translates to:
  /// **'{machine}: {title}'**
  String pushTitleWithMachine(String machine, String title);

  /// No description provided for @readOpen.
  ///
  /// In en, this message translates to:
  /// **'Read'**
  String get readOpen;

  /// No description provided for @readOpenHint.
  ///
  /// In en, this message translates to:
  /// **'Read the output as plain text'**
  String get readOpenHint;

  /// No description provided for @readTitle.
  ///
  /// In en, this message translates to:
  /// **'Read mode'**
  String get readTitle;

  /// No description provided for @readBack.
  ///
  /// In en, this message translates to:
  /// **'Back to terminal'**
  String get readBack;

  /// No description provided for @readSearch.
  ///
  /// In en, this message translates to:
  /// **'Search'**
  String get readSearch;

  /// No description provided for @readNoMatch.
  ///
  /// In en, this message translates to:
  /// **'No match'**
  String get readNoMatch;

  /// No description provided for @readPrev.
  ///
  /// In en, this message translates to:
  /// **'Previous match'**
  String get readPrev;

  /// No description provided for @readNext.
  ///
  /// In en, this message translates to:
  /// **'Next match'**
  String get readNext;

  /// No description provided for @readJumpError.
  ///
  /// In en, this message translates to:
  /// **'Jump to error'**
  String get readJumpError;

  /// No description provided for @readNoError.
  ///
  /// In en, this message translates to:
  /// **'No error line'**
  String get readNoError;

  /// No description provided for @readCopyAll.
  ///
  /// In en, this message translates to:
  /// **'Copy all'**
  String get readCopyAll;

  /// No description provided for @readCopied.
  ///
  /// In en, this message translates to:
  /// **'Copied'**
  String get readCopied;

  /// No description provided for @readEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing to read yet'**
  String get readEmpty;

  /// No description provided for @readLastLines.
  ///
  /// In en, this message translates to:
  /// **'Last {n} lines'**
  String readLastLines(int n);

  /// No description provided for @readMatchCount.
  ///
  /// In en, this message translates to:
  /// **'{i} of {n}'**
  String readMatchCount(int i, int n);

  /// No description provided for @termKeysLabel.
  ///
  /// In en, this message translates to:
  /// **'Terminal keys'**
  String get termKeysLabel;

  /// No description provided for @shareTitle.
  ///
  /// In en, this message translates to:
  /// **'Share to a session'**
  String get shareTitle;

  /// No description provided for @sharePreview.
  ///
  /// In en, this message translates to:
  /// **'Preview'**
  String get sharePreview;

  /// No description provided for @shareMachine.
  ///
  /// In en, this message translates to:
  /// **'Computer'**
  String get shareMachine;

  /// No description provided for @sharePane.
  ///
  /// In en, this message translates to:
  /// **'Session'**
  String get sharePane;

  /// No description provided for @shareOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline'**
  String get shareOffline;

  /// No description provided for @shareConnecting.
  ///
  /// In en, this message translates to:
  /// **'Connecting'**
  String get shareConnecting;

  /// No description provided for @shareNoMachine.
  ///
  /// In en, this message translates to:
  /// **'No paired computer yet'**
  String get shareNoMachine;

  /// No description provided for @shareNoPane.
  ///
  /// In en, this message translates to:
  /// **'No session to insert into on this computer'**
  String get shareNoPane;

  /// No description provided for @shareInsert.
  ///
  /// In en, this message translates to:
  /// **'Insert'**
  String get shareInsert;

  /// No description provided for @shareHint.
  ///
  /// In en, this message translates to:
  /// **'Goes into the input box. Nothing is sent.'**
  String get shareHint;

  /// No description provided for @shareInserted.
  ///
  /// In en, this message translates to:
  /// **'Inserted, not sent'**
  String get shareInserted;

  /// No description provided for @shareImage.
  ///
  /// In en, this message translates to:
  /// **'Image'**
  String get shareImage;

  /// No description provided for @shareNoUpload.
  ///
  /// In en, this message translates to:
  /// **'This computer cannot receive images'**
  String get shareNoUpload;

  /// No description provided for @shareSecretFound.
  ///
  /// In en, this message translates to:
  /// **'{n} possible secrets found'**
  String shareSecretFound(int n);

  /// No description provided for @shareSecretDrop.
  ///
  /// In en, this message translates to:
  /// **'Remove'**
  String get shareSecretDrop;

  /// No description provided for @shareTruncated.
  ///
  /// In en, this message translates to:
  /// **'Cut to {kb} KB'**
  String shareTruncated(int kb);

  /// No description provided for @shareTooLarge.
  ///
  /// In en, this message translates to:
  /// **'Too large to share'**
  String get shareTooLarge;

  /// No description provided for @shareUnsupported.
  ///
  /// In en, this message translates to:
  /// **'This content type is not supported'**
  String get shareUnsupported;

  /// No description provided for @shareEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing to share'**
  String get shareEmpty;

  /// No description provided for @reviewHint.
  ///
  /// In en, this message translates to:
  /// **'Short note for the agent'**
  String get reviewHint;

  /// No description provided for @reviewLineTitle.
  ///
  /// In en, this message translates to:
  /// **'Line {line}'**
  String reviewLineTitle(int line);

  /// No description provided for @reviewOldLineTitle.
  ///
  /// In en, this message translates to:
  /// **'Old line {line}'**
  String reviewOldLineTitle(int line);

  /// No description provided for @reviewSave.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get reviewSave;

  /// No description provided for @reviewRemove.
  ///
  /// In en, this message translates to:
  /// **'Remove comment'**
  String get reviewRemove;

  /// No description provided for @reviewCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 comment} other{{count} comments}}'**
  String reviewCount(int count);

  /// No description provided for @reviewSend.
  ///
  /// In en, this message translates to:
  /// **'Send to agent'**
  String get reviewSend;

  /// No description provided for @reviewNotSent.
  ///
  /// In en, this message translates to:
  /// **'Not sent yet. Press send to give it to the agent.'**
  String get reviewNotSent;

  /// No description provided for @reviewPromptHead.
  ///
  /// In en, this message translates to:
  /// **'Please address these review comments:'**
  String get reviewPromptHead;

  /// No description provided for @reviewMark.
  ///
  /// In en, this message translates to:
  /// **'Mark as reviewed'**
  String get reviewMark;

  /// No description provided for @reviewUnmark.
  ///
  /// In en, this message translates to:
  /// **'Remove reviewed mark'**
  String get reviewUnmark;

  /// No description provided for @reviewSeen.
  ///
  /// In en, this message translates to:
  /// **'Reviewed'**
  String get reviewSeen;

  /// No description provided for @reviewPage.
  ///
  /// In en, this message translates to:
  /// **'{index} of {total}'**
  String reviewPage(int index, int total);

  /// No description provided for @reviewHunkShow.
  ///
  /// In en, this message translates to:
  /// **'Show {count} lines'**
  String reviewHunkShow(int count);

  /// No description provided for @reviewNoChat.
  ///
  /// In en, this message translates to:
  /// **'This agent has no chat view. Open its chat first.'**
  String get reviewNoChat;

  /// No description provided for @reviewLeft.
  ///
  /// In en, this message translates to:
  /// **'{count} left for the next send'**
  String reviewLeft(int count);

  /// No description provided for @reviewPickAgent.
  ///
  /// In en, this message translates to:
  /// **'Send the review to which agent?'**
  String get reviewPickAgent;

  /// No description provided for @reviewHasComment.
  ///
  /// In en, this message translates to:
  /// **'Has comment'**
  String get reviewHasComment;

  /// No description provided for @sleepTitle.
  ///
  /// In en, this message translates to:
  /// **'Sleep mode'**
  String get sleepTitle;

  /// No description provided for @sleepHint.
  ///
  /// In en, this message translates to:
  /// **'Quiet alerts at night, still recorded.'**
  String get sleepHint;

  /// No description provided for @sleepStart.
  ///
  /// In en, this message translates to:
  /// **'Starts'**
  String get sleepStart;

  /// No description provided for @sleepEnd.
  ///
  /// In en, this message translates to:
  /// **'Ends'**
  String get sleepEnd;

  /// No description provided for @sleepKeepWaiting.
  ///
  /// In en, this message translates to:
  /// **'Still alert on permission waits'**
  String get sleepKeepWaiting;

  /// No description provided for @sleepKeepError.
  ///
  /// In en, this message translates to:
  /// **'Still alert on errors'**
  String get sleepKeepError;

  /// No description provided for @sleepQuietChannel.
  ///
  /// In en, this message translates to:
  /// **'Quiet alerts'**
  String get sleepQuietChannel;

  /// No description provided for @sleepDigestChannel.
  ///
  /// In en, this message translates to:
  /// **'Morning digest'**
  String get sleepDigestChannel;

  /// No description provided for @sleepDigestTitle.
  ///
  /// In en, this message translates to:
  /// **'Morning digest'**
  String get sleepDigestTitle;

  /// No description provided for @sleepDigestBody.
  ///
  /// In en, this message translates to:
  /// **'Last night: {parts}'**
  String sleepDigestBody(String parts);

  /// No description provided for @sleepPartDone.
  ///
  /// In en, this message translates to:
  /// **'{count} done'**
  String sleepPartDone(int count);

  /// No description provided for @sleepPartError.
  ///
  /// In en, this message translates to:
  /// **'{count} failed'**
  String sleepPartError(int count);

  /// No description provided for @sleepPartWaiting.
  ///
  /// In en, this message translates to:
  /// **'{count} waiting for you'**
  String sleepPartWaiting(int count);

  /// No description provided for @updTitle.
  ///
  /// In en, this message translates to:
  /// **'Updates'**
  String get updTitle;

  /// No description provided for @updVersion.
  ///
  /// In en, this message translates to:
  /// **'Version {v}'**
  String updVersion(String v);

  /// No description provided for @updCheck.
  ///
  /// In en, this message translates to:
  /// **'Check for updates'**
  String get updCheck;

  /// No description provided for @updChecking.
  ///
  /// In en, this message translates to:
  /// **'Checking'**
  String get updChecking;

  /// No description provided for @updUpToDate.
  ///
  /// In en, this message translates to:
  /// **'You have the latest version.'**
  String get updUpToDate;

  /// No description provided for @updOffline.
  ///
  /// In en, this message translates to:
  /// **'No connection. Try again.'**
  String get updOffline;

  /// No description provided for @updFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not check. Try again.'**
  String get updFailed;

  /// No description provided for @updAvailable.
  ///
  /// In en, this message translates to:
  /// **'Version {v} is available'**
  String updAvailable(String v);

  /// No description provided for @updInstall.
  ///
  /// In en, this message translates to:
  /// **'Download and install'**
  String get updInstall;

  /// No description provided for @updNoApk.
  ///
  /// In en, this message translates to:
  /// **'This release has no Android file.'**
  String get updNoApk;

  /// No description provided for @updNoDigest.
  ///
  /// In en, this message translates to:
  /// **'This file has no checksum, so it is not installed.'**
  String get updNoDigest;

  /// No description provided for @updDownloading.
  ///
  /// In en, this message translates to:
  /// **'Downloading {percent}%'**
  String updDownloading(int percent);

  /// No description provided for @updErrNetwork.
  ///
  /// In en, this message translates to:
  /// **'Could not reach GitHub. Try again.'**
  String get updErrNetwork;

  /// No description provided for @updDismiss.
  ///
  /// In en, this message translates to:
  /// **'Dismiss'**
  String get updDismiss;

  /// No description provided for @qdTitle.
  ///
  /// In en, this message translates to:
  /// **'Test devices'**
  String get qdTitle;

  /// No description provided for @qdNoAdb.
  ///
  /// In en, this message translates to:
  /// **'adb is not set up on the computer.'**
  String get qdNoAdb;

  /// No description provided for @qdNoDevices.
  ///
  /// In en, this message translates to:
  /// **'No test device online. Plug one in over USB or connect it in Devices on the computer.'**
  String get qdNoDevices;

  /// No description provided for @qdNoApps.
  ///
  /// In en, this message translates to:
  /// **'No build yet. Run the app once from Run on the computer.'**
  String get qdNoApps;

  /// No description provided for @qdApp.
  ///
  /// In en, this message translates to:
  /// **'Build'**
  String get qdApp;

  /// No description provided for @qdOnline.
  ///
  /// In en, this message translates to:
  /// **'Online'**
  String get qdOnline;

  /// No description provided for @qdNotReady.
  ///
  /// In en, this message translates to:
  /// **'Not ready'**
  String get qdNotReady;

  /// No description provided for @qdEmulator.
  ///
  /// In en, this message translates to:
  /// **'Emulator'**
  String get qdEmulator;

  /// No description provided for @qdInstall.
  ///
  /// In en, this message translates to:
  /// **'Install latest'**
  String get qdInstall;

  /// No description provided for @qdLaunch.
  ///
  /// In en, this message translates to:
  /// **'Open app'**
  String get qdLaunch;

  /// No description provided for @qdShot.
  ///
  /// In en, this message translates to:
  /// **'Screenshot'**
  String get qdShot;

  /// No description provided for @qdClear.
  ///
  /// In en, this message translates to:
  /// **'Clear data'**
  String get qdClear;

  /// No description provided for @qdReinstall.
  ///
  /// In en, this message translates to:
  /// **'Reinstall'**
  String get qdReinstall;

  /// No description provided for @qdLog.
  ///
  /// In en, this message translates to:
  /// **'Run log'**
  String get qdLog;

  /// No description provided for @qdLocked.
  ///
  /// In en, this message translates to:
  /// **'Only a phone with Full access can control test devices. Change it in Settings, Remote on the computer.'**
  String get qdLocked;

  /// No description provided for @qdNoShot.
  ///
  /// In en, this message translates to:
  /// **'No screenshot yet'**
  String get qdNoShot;

  /// No description provided for @qdShotAt.
  ///
  /// In en, this message translates to:
  /// **'Taken at {time}'**
  String qdShotAt(String time);

  /// No description provided for @qdShotLabel.
  ///
  /// In en, this message translates to:
  /// **'Latest screenshot of {device}'**
  String qdShotLabel(String device);

  /// No description provided for @qdOpened.
  ///
  /// In en, this message translates to:
  /// **'App opened'**
  String get qdOpened;

  /// No description provided for @qdDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get qdDone;

  /// No description provided for @qdAuthFailed.
  ///
  /// In en, this message translates to:
  /// **'Not confirmed on this phone.'**
  String get qdAuthFailed;

  /// No description provided for @qdActionOn.
  ///
  /// In en, this message translates to:
  /// **'{action}, {device}'**
  String qdActionOn(String action, String device);

  /// No description provided for @qdErrNotConnected.
  ///
  /// In en, this message translates to:
  /// **'The device is not connected.'**
  String get qdErrNotConnected;

  /// No description provided for @qdErrNoApk.
  ///
  /// In en, this message translates to:
  /// **'This build has no APK to install.'**
  String get qdErrNoApk;

  /// No description provided for @qdErrNoLauncher.
  ///
  /// In en, this message translates to:
  /// **'The app has no launch screen.'**
  String get qdErrNoLauncher;

  /// No description provided for @qdErrLaunch.
  ///
  /// In en, this message translates to:
  /// **'The app did not open.'**
  String get qdErrLaunch;

  /// No description provided for @qdErrSecure.
  ///
  /// In en, this message translates to:
  /// **'The screen is protected and cannot be captured.'**
  String get qdErrSecure;

  /// No description provided for @qdErrCapture.
  ///
  /// In en, this message translates to:
  /// **'Could not take a screenshot.'**
  String get qdErrCapture;

  /// No description provided for @qdErrSignature.
  ///
  /// In en, this message translates to:
  /// **'Signature differs from the installed app. Use Reinstall.'**
  String get qdErrSignature;

  /// No description provided for @qdErrStorage.
  ///
  /// In en, this message translates to:
  /// **'The device is out of storage.'**
  String get qdErrStorage;

  /// No description provided for @qdErrDowngrade.
  ///
  /// In en, this message translates to:
  /// **'The installed version is newer. Use Reinstall.'**
  String get qdErrDowngrade;

  /// No description provided for @qdErrUnauthorized.
  ///
  /// In en, this message translates to:
  /// **'Allow USB debugging on the device first.'**
  String get qdErrUnauthorized;

  /// No description provided for @qdErrAdb.
  ///
  /// In en, this message translates to:
  /// **'adb is not available on the computer.'**
  String get qdErrAdb;

  /// No description provided for @qdErrAction.
  ///
  /// In en, this message translates to:
  /// **'The action failed ({code}).'**
  String qdErrAction(String code);

  /// No description provided for @bootFailedTitle.
  ///
  /// In en, this message translates to:
  /// **'Could not start'**
  String get bootFailedTitle;

  /// No description provided for @bootFailedBody.
  ///
  /// In en, this message translates to:
  /// **'Orrery Remote did not finish starting. Try again.'**
  String get bootFailedBody;

  /// No description provided for @bootRetry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get bootRetry;

  /// No description provided for @msTitle.
  ///
  /// In en, this message translates to:
  /// **'Machine status'**
  String get msTitle;

  /// No description provided for @msNoMachines.
  ///
  /// In en, this message translates to:
  /// **'No paired machine.'**
  String get msNoMachines;

  /// No description provided for @msNoProjects.
  ///
  /// In en, this message translates to:
  /// **'No project open on this machine.'**
  String get msNoProjects;

  /// No description provided for @msAhead.
  ///
  /// In en, this message translates to:
  /// **'{count} commits ahead'**
  String msAhead(int count);

  /// No description provided for @msBehind.
  ///
  /// In en, this message translates to:
  /// **'{count} commits behind'**
  String msBehind(int count);

  /// No description provided for @msHandoffLine.
  ///
  /// In en, this message translates to:
  /// **'{name}, {time} ago'**
  String msHandoffLine(String name, String time);

  /// No description provided for @msPipeline.
  ///
  /// In en, this message translates to:
  /// **'Pipeline: {count} phases left'**
  String msPipeline(int count);

  /// No description provided for @msOpenHandoff.
  ///
  /// In en, this message translates to:
  /// **'Open handoff on this machine'**
  String get msOpenHandoff;

  /// No description provided for @msNeedFull.
  ///
  /// In en, this message translates to:
  /// **'Needs Full access for this phone.'**
  String get msNeedFull;

  /// No description provided for @msPickPane.
  ///
  /// In en, this message translates to:
  /// **'Pick a pane'**
  String get msPickPane;

  /// No description provided for @msPrefilled.
  ///
  /// In en, this message translates to:
  /// **'Filled in on the computer. Press Enter there to run.'**
  String get msPrefilled;

  /// No description provided for @apkViaWifi.
  ///
  /// In en, this message translates to:
  /// **'Via Wi-Fi'**
  String get apkViaWifi;

  /// No description provided for @apkViaRelay.
  ///
  /// In en, this message translates to:
  /// **'Via relay'**
  String get apkViaRelay;

  /// No description provided for @apkVersionLine.
  ///
  /// In en, this message translates to:
  /// **'Version {v}'**
  String apkVersionLine(String v);

  /// No description provided for @apkErrRelay.
  ///
  /// In en, this message translates to:
  /// **'Could not reach the computer through the relay. Try again.'**
  String get apkErrRelay;

  /// No description provided for @chatManageMachines.
  ///
  /// In en, this message translates to:
  /// **'Manage computers'**
  String get chatManageMachines;

  /// No description provided for @chatReplyOpen.
  ///
  /// In en, this message translates to:
  /// **'Reply'**
  String get chatReplyOpen;

  /// No description provided for @roleViewOnly.
  ///
  /// In en, this message translates to:
  /// **'This phone is view only'**
  String get roleViewOnly;

  /// No description provided for @roleNeedFull.
  ///
  /// In en, this message translates to:
  /// **'Needs Full access on the computer'**
  String get roleNeedFull;

  /// No description provided for @roleNeedFullShell.
  ///
  /// In en, this message translates to:
  /// **'Messages starting with ! need Full access on the computer'**
  String get roleNeedFullShell;

  /// No description provided for @roleNoChat.
  ///
  /// In en, this message translates to:
  /// **'Needs Chat access on the computer'**
  String get roleNoChat;

  /// No description provided for @pushAlertsChannel.
  ///
  /// In en, this message translates to:
  /// **'Alerts'**
  String get pushAlertsChannel;

  /// No description provided for @pushFixedClashTitle.
  ///
  /// In en, this message translates to:
  /// **'Files touched across projects'**
  String get pushFixedClashTitle;

  /// No description provided for @pushFixedClashBody.
  ///
  /// In en, this message translates to:
  /// **'Two projects edited the same file. Open Orrery on the computer.'**
  String get pushFixedClashBody;

  /// No description provided for @pushFixedCrashTitle.
  ///
  /// In en, this message translates to:
  /// **'App crashed on a test device'**
  String get pushFixedCrashTitle;

  /// No description provided for @pushFixedCrashBody.
  ///
  /// In en, this message translates to:
  /// **'Open Orrery to see the crash.'**
  String get pushFixedCrashBody;

  /// No description provided for @pipTitle.
  ///
  /// In en, this message translates to:
  /// **'Pipeline and work packages'**
  String get pipTitle;

  /// No description provided for @pipEmpty.
  ///
  /// In en, this message translates to:
  /// **'No pipeline or work package in the projects of open panes.'**
  String get pipEmpty;

  /// No description provided for @pipColWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting'**
  String get pipColWaiting;

  /// No description provided for @pipColRunning.
  ///
  /// In en, this message translates to:
  /// **'Running'**
  String get pipColRunning;

  /// No description provided for @pipColTodo.
  ///
  /// In en, this message translates to:
  /// **'To do'**
  String get pipColTodo;

  /// No description provided for @pipColDone.
  ///
  /// In en, this message translates to:
  /// **'Done'**
  String get pipColDone;

  /// No description provided for @pipReasonGate.
  ///
  /// In en, this message translates to:
  /// **'Gate {note}'**
  String pipReasonGate(String note);

  /// No description provided for @pipReasonFailed.
  ///
  /// In en, this message translates to:
  /// **'Failed: {note}'**
  String pipReasonFailed(String note);

  /// No description provided for @pipReasonFailedBare.
  ///
  /// In en, this message translates to:
  /// **'Phase failed'**
  String get pipReasonFailedBare;

  /// No description provided for @pipReasonStopped.
  ///
  /// In en, this message translates to:
  /// **'Pipeline stopped'**
  String get pipReasonStopped;

  /// No description provided for @pipReasonAgent.
  ///
  /// In en, this message translates to:
  /// **'Agent is waiting'**
  String get pipReasonAgent;

  /// No description provided for @pipReasonPartial.
  ///
  /// In en, this message translates to:
  /// **'Report: partial'**
  String get pipReasonPartial;

  /// No description provided for @pipReasonBlocked.
  ///
  /// In en, this message translates to:
  /// **'Report: blocked'**
  String get pipReasonBlocked;

  /// No description provided for @pipPhasesDone.
  ///
  /// In en, this message translates to:
  /// **'{done} of {total} phases done'**
  String pipPhasesDone(int done, int total);

  /// No description provided for @pipDiffStat.
  ///
  /// In en, this message translates to:
  /// **'{files} files, +{added} -{removed}'**
  String pipDiffStat(int files, int added, int removed);

  /// No description provided for @pipMerge.
  ///
  /// In en, this message translates to:
  /// **'Fill in merge command'**
  String get pipMerge;

  /// No description provided for @pipMergeFilled.
  ///
  /// In en, this message translates to:
  /// **'Typed on the computer. Press Enter there to merge.'**
  String get pipMergeFilled;

  /// No description provided for @pipOpenPane.
  ///
  /// In en, this message translates to:
  /// **'Open pane'**
  String get pipOpenPane;

  /// No description provided for @pipPaneGone.
  ///
  /// In en, this message translates to:
  /// **'That pane is no longer open.'**
  String get pipPaneGone;

  /// No description provided for @pipNeedFull.
  ///
  /// In en, this message translates to:
  /// **'Merge needs Full access.'**
  String get pipNeedFull;

  /// No description provided for @stlTitle.
  ///
  /// In en, this message translates to:
  /// **'Sub-agents over time'**
  String get stlTitle;

  /// No description provided for @errRoleDenied.
  ///
  /// In en, this message translates to:
  /// **'This phone\'s role does not allow this action'**
  String get errRoleDenied;

  /// No description provided for @adoptTag.
  ///
  /// In en, this message translates to:
  /// **'Outside Orrery'**
  String get adoptTag;

  /// No description provided for @adoptButton.
  ///
  /// In en, this message translates to:
  /// **'Open in Orrery'**
  String get adoptButton;

  /// No description provided for @adoptTitleIdle.
  ///
  /// In en, this message translates to:
  /// **'Open in Orrery?'**
  String get adoptTitleIdle;

  /// No description provided for @adoptTitleBusy.
  ///
  /// In en, this message translates to:
  /// **'Open in Orrery when idle?'**
  String get adoptTitleBusy;

  /// No description provided for @adoptTitleAsking.
  ///
  /// In en, this message translates to:
  /// **'Answer in the other terminal first'**
  String get adoptTitleAsking;

  /// No description provided for @adoptTitleGone.
  ///
  /// In en, this message translates to:
  /// **'Open in Orrery?'**
  String get adoptTitleGone;

  /// No description provided for @adoptBodyIdle.
  ///
  /// In en, this message translates to:
  /// **'Orrery will close the agent in the external terminal and reopen the same session in an Orrery pane. History is kept.'**
  String get adoptBodyIdle;

  /// No description provided for @adoptBodyBusy.
  ///
  /// In en, this message translates to:
  /// **'The agent is working. Orrery waits until it is idle, then closes it in the external terminal and reopens the session in a pane. History is kept.'**
  String get adoptBodyBusy;

  /// No description provided for @adoptBodyAsking.
  ///
  /// In en, this message translates to:
  /// **'The agent is waiting for an answer. Answer in the external terminal first. Orrery does not close it while a question is open.'**
  String get adoptBodyAsking;

  /// No description provided for @adoptBodyGone.
  ///
  /// In en, this message translates to:
  /// **'The agent already exited in the external terminal. Orrery opens the session in a pane directly. History is kept.'**
  String get adoptBodyGone;

  /// No description provided for @adoptConfirmIdle.
  ///
  /// In en, this message translates to:
  /// **'Close and open'**
  String get adoptConfirmIdle;

  /// No description provided for @adoptConfirmBusy.
  ///
  /// In en, this message translates to:
  /// **'Wait and open'**
  String get adoptConfirmBusy;

  /// No description provided for @adoptConfirmAsking.
  ///
  /// In en, this message translates to:
  /// **'Wait and open'**
  String get adoptConfirmAsking;

  /// No description provided for @adoptConfirmGone.
  ///
  /// In en, this message translates to:
  /// **'Open'**
  String get adoptConfirmGone;

  /// No description provided for @adoptStageWaiting.
  ///
  /// In en, this message translates to:
  /// **'Waiting until the agent is idle'**
  String get adoptStageWaiting;

  /// No description provided for @adoptStageAsking.
  ///
  /// In en, this message translates to:
  /// **'Waiting for your answer in the external terminal'**
  String get adoptStageAsking;

  /// No description provided for @adoptStageStopping.
  ///
  /// In en, this message translates to:
  /// **'Closing the agent in the external terminal'**
  String get adoptStageStopping;

  /// No description provided for @adoptStageOpen.
  ///
  /// In en, this message translates to:
  /// **'Pane opened on the computer'**
  String get adoptStageOpen;

  /// No description provided for @adoptStageFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not open in Orrery'**
  String get adoptStageFailed;

  /// No description provided for @adoptStageCanceled.
  ///
  /// In en, this message translates to:
  /// **'Canceled'**
  String get adoptStageCanceled;

  /// No description provided for @adoptWaitingHint.
  ///
  /// In en, this message translates to:
  /// **'Nothing is closed until the agent is idle. You can hide this and keep using the app.'**
  String get adoptWaitingHint;

  /// No description provided for @adoptOpenedHint.
  ///
  /// In en, this message translates to:
  /// **'The session now runs in an Orrery pane. Chat, replies and notifications work as usual.'**
  String get adoptOpenedHint;

  /// No description provided for @adoptCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get adoptCancel;

  /// No description provided for @adoptClose.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get adoptClose;

  /// No description provided for @adoptHide.
  ///
  /// In en, this message translates to:
  /// **'Hide'**
  String get adoptHide;

  /// No description provided for @adoptErrInPane.
  ///
  /// In en, this message translates to:
  /// **'This session is already in an Orrery pane'**
  String get adoptErrInPane;

  /// No description provided for @adoptErrChanged.
  ///
  /// In en, this message translates to:
  /// **'The session is gone or changed. Check the list and try again'**
  String get adoptErrChanged;

  /// No description provided for @adoptErrNoResume.
  ///
  /// In en, this message translates to:
  /// **'This session cannot be resumed in Orrery'**
  String get adoptErrNoResume;

  /// No description provided for @adoptErrSelf.
  ///
  /// In en, this message translates to:
  /// **'This agent is running Orrery itself and cannot be closed'**
  String get adoptErrSelf;

  /// No description provided for @adoptErrUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Open the Orrery window on the computer first'**
  String get adoptErrUnavailable;

  /// No description provided for @adoptErrNewTurn.
  ///
  /// In en, this message translates to:
  /// **'A new turn started. Try again when the agent is idle'**
  String get adoptErrNewTurn;

  /// No description provided for @adoptErrTimeout.
  ///
  /// In en, this message translates to:
  /// **'The agent stayed busy for 30 minutes. Stopped waiting'**
  String get adoptErrTimeout;

  /// No description provided for @adoptErrStuck.
  ///
  /// In en, this message translates to:
  /// **'The agent did not exit within 10 seconds'**
  String get adoptErrStuck;

  /// No description provided for @adoptErrStopping.
  ///
  /// In en, this message translates to:
  /// **'Already closing, cannot cancel now'**
  String get adoptErrStopping;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'vi'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'vi':
      return AppLocalizationsVi();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
