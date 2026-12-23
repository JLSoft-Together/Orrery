// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'Orrery Remote';

  @override
  String get spikeTooltip => 'Terminal benchmark';

  @override
  String get pairMachine => 'Pair a computer';

  @override
  String get noMachines => 'No computer paired yet';

  @override
  String get noMachinesHint =>
      'Open Settings > Remote in Orrery on your computer and scan the QR code.';

  @override
  String forgetTitle(String name) {
    return 'Remove $name?';
  }

  @override
  String get forgetBody =>
      'This phone forgets the computer and its cached data. You can pair again later.';

  @override
  String get cancel => 'Cancel';

  @override
  String get forget => 'Remove';

  @override
  String lastSeenAt(String time) {
    return 'Old data, $time';
  }

  @override
  String panesCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count panes',
      one: '1 pane',
      zero: 'No panes',
    );
    return '$_temp0';
  }

  @override
  String needsYouCount(int count) {
    return '$count need you';
  }

  @override
  String runningCount(int count) {
    return '$count running';
  }

  @override
  String doneCount(int count) {
    return '$count done';
  }

  @override
  String subagentsCount(int count) {
    return '$count subagents';
  }

  @override
  String get statusWorking => 'Running';

  @override
  String get statusSubagents => 'Subagents running';

  @override
  String get statusAsked => 'Needs permission';

  @override
  String get statusFailed => 'Failed';

  @override
  String get statusDone => 'Done';

  @override
  String get statusStarting => 'Starting';

  @override
  String get statusEnded => 'Ended';

  @override
  String get statusParked => 'Parked';

  @override
  String get statusIdle => 'Idle';

  @override
  String get linkIdle => 'Not connected';

  @override
  String get linkDiscovering => 'Looking for computer';

  @override
  String get linkHandshaking => 'Connecting';

  @override
  String get linkLan => 'LAN';

  @override
  String get linkRelay => 'Relay';

  @override
  String linkReconnecting(int attempt) {
    return 'Reconnecting, try $attempt';
  }

  @override
  String get linkOffline => 'Offline';

  @override
  String get linkProtoTooOld => 'Update needed';

  @override
  String get linkRevoked => 'Revoked';

  @override
  String get reasonDesktopAbsent =>
      'The computer is not reachable through the relay.';

  @override
  String get reasonRemoteOff => 'Remote is turned off on the computer.';

  @override
  String get reasonRestarting => 'The computer is restarting Orrery.';

  @override
  String get reasonTokenExpired =>
      'Relay access expired. Join the same Wi-Fi once to renew it.';

  @override
  String get reasonRateLimited => 'Too many attempts. Waiting before retrying.';

  @override
  String get reasonNetworkLost => 'No network on this phone.';

  @override
  String get reasonNoRoute => 'No route to the computer.';

  @override
  String get reasonHandshakeFailed => 'Secure handshake failed.';

  @override
  String offlineBanner(String time) {
    return 'Computer offline, data from $time';
  }

  @override
  String get offlineNoData => 'Computer offline, no saved data';

  @override
  String get retry => 'Retry';

  @override
  String get errDenied => 'The computer refused this action.';

  @override
  String get errBusy => 'The pane is busy. Try again in a moment.';

  @override
  String get errLimit => 'Limit reached.';

  @override
  String get errNotFound => 'Not found. It may have been closed.';

  @override
  String get errInvalid => 'Invalid request.';

  @override
  String get errTimeout => 'The computer did not answer in time.';

  @override
  String get errOffline => 'Computer offline.';

  @override
  String get errRate => 'Too many commands. Slow down.';

  @override
  String get errNeedsAuth =>
      'This command needs device authentication. Update the app to send it.';

  @override
  String get errProto => 'App and desktop versions do not match.';

  @override
  String get errInternal => 'Something went wrong on the computer.';

  @override
  String get revokedTitle => 'The computer revoked this phone';

  @override
  String get revokedBody =>
      'Saved data was deleted. Pair again from Settings > Remote on the computer.';

  @override
  String get removeMachine => 'Remove computer';

  @override
  String get protoTitle => 'Update the app or the desktop';

  @override
  String get protoBody =>
      'This app and Orrery on the computer speak different protocol versions.';

  @override
  String get back => 'Back';

  @override
  String confirmMore(int count) {
    return '$count more waiting';
  }

  @override
  String confirmExpires(int seconds) {
    return 'Cancels itself in $seconds s';
  }

  @override
  String get missionControl => 'Mission Control';

  @override
  String get inbox => 'Inbox';

  @override
  String get more => 'More';

  @override
  String reopenPane(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Reopen closed pane ($count)',
      zero: 'Reopen closed pane',
    );
    return '$_temp0';
  }

  @override
  String get openPane => 'Open pane';

  @override
  String get workspaceLoading => 'Loading workspace';

  @override
  String get workspaceEmpty => 'Workspace is empty';

  @override
  String get workspaceEmptyHint =>
      'Open a pane to start working from your phone.';

  @override
  String get otherProject => 'No project';

  @override
  String get inboxEmpty => 'Nothing needs you';

  @override
  String get inboxEmptyHint =>
      'Permission requests and finished work show up here.';

  @override
  String get inboxWaiting => 'waiting for you';

  @override
  String get inboxDone => 'finished';

  @override
  String get inboxGroupMenu => 'Waiting on a menu';

  @override
  String get inboxGroupPermission => 'Asking permission';

  @override
  String get inboxGroupQuestion => 'Questions';

  @override
  String get inboxGroupClash => 'Same file';

  @override
  String get inboxGroupError => 'Errors';

  @override
  String get inboxGroupNote => 'Agent notes';

  @override
  String get inboxGroupDone => 'Done, not seen';

  @override
  String get inboxReasonMenu => 'Waiting for a menu choice';

  @override
  String get inboxReasonPermission => 'Asking permission';

  @override
  String get inboxReasonQuestion => 'Waiting for your answer';

  @override
  String inboxReasonClash(String file, String peer) {
    return 'Editing $file with $peer';
  }

  @override
  String get inboxReasonFailed => 'Failed';

  @override
  String get inboxReasonLoop => 'Failing the same way again and again';

  @override
  String get inboxReasonChecks => 'Checks failed in its folder';

  @override
  String get inboxReasonStuck => 'Quiet while working';

  @override
  String get inboxReasonNote => 'Left you a note';

  @override
  String get inboxReasonDone => 'Finished, not looked at yet';

  @override
  String get filterAll => 'All';

  @override
  String get filterNeeds => 'Needs you';

  @override
  String get filterRunning => 'Running';

  @override
  String get filterDone => 'Done';

  @override
  String get filterIdle => 'Idle';

  @override
  String get missionEmpty => 'No pane matches this filter';

  @override
  String get tabClosed => 'This tab was closed on the computer';

  @override
  String get linkUnknownMachine => 'This computer is not paired on this phone';

  @override
  String get linkPaneGone => 'That pane is no longer open';

  @override
  String get paneClosed => 'The pane you were viewing was closed';

  @override
  String get tabActions => 'Tab actions';

  @override
  String get renameTab => 'Rename tab';

  @override
  String get renameSession => 'Rename session';

  @override
  String get renameSessionHint => 'Empty = original title';

  @override
  String get renameMachine => 'Rename computer';

  @override
  String get renameMachineHint => 'Empty = name set on the computer';

  @override
  String machineOriginal(String name) {
    return 'Named $name on the computer';
  }

  @override
  String get renameHint => 'Empty = default name';

  @override
  String get save => 'Save';

  @override
  String get movePane => 'Move pane to another tab';

  @override
  String get compact => 'Compact';

  @override
  String get compactTitle => 'Compact this agent?';

  @override
  String get compactBody =>
      'Orrery sends the handoff prompt and /compact into this pane.';

  @override
  String get closePane => 'Close pane';

  @override
  String closePaneTitle(String title) {
    return 'Close $title?';
  }

  @override
  String get closePaneBody =>
      'The pane closes on the computer too. You can reopen it from the menu.';

  @override
  String get tapToView => 'Tap to view';

  @override
  String get typerYou => 'You are typing';

  @override
  String get typerViewOnly => 'View only';

  @override
  String get typeDirect => 'Type straight into the terminal';

  @override
  String get inputHint => 'Message or command';

  @override
  String get inputOffline => 'Offline, cannot type';

  @override
  String get send => 'Send';

  @override
  String get answerYes => 'Yes';

  @override
  String get answerYesAlways => 'Yes, always';

  @override
  String get answerNo => 'No';

  @override
  String get answerEsc => 'Esc';

  @override
  String get paneNotTerminal =>
      'This pane is not a terminal. Open it on the computer.';

  @override
  String get attachLimit =>
      'Only 4 terminals can be watched at once. Close one first.';

  @override
  String sessionEnded(int code) {
    return 'Session ended (code $code)';
  }

  @override
  String get sessionLost => 'Lost the terminal on the computer';

  @override
  String get pickProject => 'Project';

  @override
  String get noProjects =>
      'No project yet. Add favorites on the computer first.';

  @override
  String get pickAgent => 'Open with';

  @override
  String get shell => 'Shell';

  @override
  String get promptOptional => 'Prompt (optional)';

  @override
  String get promptHint => 'What should the agent do first?';

  @override
  String get submitNow => 'Send it right away';

  @override
  String get submitNowHint =>
      'Off: the prompt is only typed in, you press Enter later.';

  @override
  String get openPaneAction => 'Open';

  @override
  String get paneOpened => 'Pane opened';

  @override
  String get pairBadQr => 'Invalid QR code';

  @override
  String get pairExpired =>
      'QR code expired. Create a new one on the computer.';

  @override
  String get pairNoRoute => 'Cannot find the computer on this Wi-Fi.';

  @override
  String get pairNetwork => 'Connection lost while pairing. Scan again.';

  @override
  String get pairKeyMismatch =>
      'Computer key does not match the QR code. Pairing stopped.';

  @override
  String get pairTimeout => 'The computer did not answer in time.';

  @override
  String get pairDenied => 'The computer refused the pairing.';

  @override
  String get pairProtocol => 'Protocol error while pairing.';

  @override
  String get pairing => 'Pairing...';

  @override
  String get pairViaLan => 'Pairing over Wi-Fi (LAN)...';

  @override
  String get pairViaRelay =>
      'Not on the same network, pairing through the relay...';

  @override
  String get pushTitle => 'Notifications';

  @override
  String get pushHint =>
      'Alert me when a pane needs me while the app is closed.';

  @override
  String get pushNotSetUp =>
      'Not set up on the desktop. Add a Firebase project in Orrery Settings > Remote.';

  @override
  String get pushForeign =>
      'This computer uses a different Firebase project; notifications are off for it';

  @override
  String get pushRevoked =>
      'Notification permission is off in the system settings.';

  @override
  String get pushDenied =>
      'Notification permission was refused. Allow it in the system settings.';

  @override
  String get pushUnavailable =>
      'Notifications are not available in this build.';

  @override
  String get pushContent => 'Include content';

  @override
  String get pushContentHint =>
      'Show the agent, session, project and the question in the notification. Off: fixed text only.';

  @override
  String get pushFixedDoneTitle => 'Agent finished';

  @override
  String get pushFixedDoneBody =>
      'A session finished its turn. Tap to open it.';

  @override
  String get pushFixedQuestionTitle => 'Agent has a question';

  @override
  String get pushFixedQuestionBody =>
      'A session is waiting for your answer. Tap to open it.';

  @override
  String get pushFixedPermissionTitle => 'Permission needed';

  @override
  String get pushFixedPermissionBody =>
      'A session needs your approval. Tap to open it.';

  @override
  String get pushFixedErrorTitle => 'Session error';

  @override
  String get pushFixedErrorBody =>
      'A session stopped with an error. Tap to open it.';

  @override
  String get pushFixedSecurityTitle => 'Orrery security alert';

  @override
  String get pushFixedSecurityBody =>
      'A new device, a blocked IP or a sign-in from a new place on your computer. Check Settings > Remote on the computer.';

  @override
  String get pushFixedAttentionTitle => 'Session needs attention';

  @override
  String get pushFixedAttentionBody => 'A session needs you. Tap to open it.';

  @override
  String get pushFixedRunningTitle => 'Agent is working';

  @override
  String get pushFixedRunningBody =>
      'A session has been running for a while. Tap to open it.';

  @override
  String get pushFixedOpenTitle => 'Opened from your computer';

  @override
  String get pushFixedOpenBody => 'Tap to open this pane.';

  @override
  String get pushRunningChannel => 'Running sessions';

  @override
  String get pushActionOpen => 'Open';

  @override
  String get pushActionStop => 'Stop (Esc)';

  @override
  String get pushStoppedTitle => 'Stopped';

  @override
  String get pushStoppedBody => 'Esc was sent to the pane.';

  @override
  String get stopConfirmTitle => 'Stop this agent?';

  @override
  String stopConfirmBody(String pane) {
    return 'Sends Esc to $pane. The work in progress is interrupted.';
  }

  @override
  String get stopConfirmAction => 'Stop';

  @override
  String get stopOffline => 'No connection to the computer, Esc was not sent';

  @override
  String get stopNotRunning =>
      'The agent is no longer running, nothing was sent';

  @override
  String get pushMenuStale => 'The question changed, open the pane to see it';

  @override
  String get pushFixedTestTitle => 'Orrery';

  @override
  String get pushFixedTestBody =>
      'Test notification from your computer. Push works.';

  @override
  String get pairScanHint => 'Scan the QR code in Orrery Settings';

  @override
  String get navWorkspace => 'Workspace';

  @override
  String get vMonitor => 'Monitor';

  @override
  String get vMonitorEmpty => 'No sessions on the computer right now.';

  @override
  String get monLimitTitle => 'Data too large to send';

  @override
  String monLimitBody(String size, String max) {
    return 'The computer has $size of monitor data, over the $max limit per message. Close some old sessions on the computer, then Retry.';
  }

  @override
  String get monTrimmed => 'Old data was left out to fit the size limit';

  @override
  String vTokens(String count) {
    return '$count tokens';
  }

  @override
  String vContextPct(int percent) {
    return 'context $percent%';
  }

  @override
  String get vNotInWorkspace => 'This session is not open in the Workspace.';

  @override
  String get vViewerMenu => 'Explorer, Changes, Git Log, Run';

  @override
  String get vExplorer => 'Explorer';

  @override
  String get vChanges => 'Changes';

  @override
  String get vGitLog => 'Git Log';

  @override
  String get vRun => 'Run';

  @override
  String get vRetry => 'Retry';

  @override
  String get vErrNotRepo => 'This folder is not a git repository.';

  @override
  String get vErrConflict => 'The file changed on the computer.';

  @override
  String get vErrMissing => 'The file no longer exists.';

  @override
  String get vErrTooLarge => 'Too large to handle on the phone.';

  @override
  String get vErrExists => 'That name already exists.';

  @override
  String get vErrNotMerged => 'The branch is not merged yet.';

  @override
  String get vErrCurrent => 'This is the current branch.';

  @override
  String get vErrNoUpstream => 'The branch has no upstream.';

  @override
  String get vErrNonFf => 'Cannot fast-forward. Update from the computer.';

  @override
  String get vErrAuth => 'The remote refused the credentials.';

  @override
  String get vErrNothing => 'Nothing to commit.';

  @override
  String get vErrEmptyMessage => 'Write a commit message first.';

  @override
  String get vErrPushed => 'That commit is already pushed.';

  @override
  String get vErrHook => 'A git hook rejected the commit.';

  @override
  String get vErrFailed => 'The command failed.';

  @override
  String get vCancelled => 'Cancelled.';

  @override
  String get vChecklist => 'Pre-merge checklist';

  @override
  String get vClEmpty => 'No items yet. Agents and the computer add them.';

  @override
  String get vClReady => 'Ready to merge';

  @override
  String vClOpen(int count) {
    return '$count open';
  }

  @override
  String get vClByAgent => 'Added by an agent';

  @override
  String get vClCheck => 'Check';

  @override
  String get vClNone => 'No check script set';

  @override
  String get vClIdle => 'Not run yet';

  @override
  String get vClRunning => 'Running';

  @override
  String get vClPass => 'Passed';

  @override
  String get vClFail => 'Failed';

  @override
  String get vClStale => 'Out of date, new commits since the run';

  @override
  String get vClRun => 'Run check';

  @override
  String get vClRunStarted => 'Check started on the computer';

  @override
  String get vErrCheckRunning => 'A check is already running on the computer.';

  @override
  String get vErrNoScript => 'Pick a check script on the computer first.';

  @override
  String get vErrNoIntegration =>
      'Turn on shell integration on the computer first.';

  @override
  String get vErrCheckOff => 'The checklist is not available for this folder.';

  @override
  String get vWaitConfirm => 'Confirm on this phone to continue.';

  @override
  String get vFindFile => 'Find file';

  @override
  String get vFindFileHint => 'Type part of a file name or path.';

  @override
  String get vFindInFile => 'Find in file';

  @override
  String get vNoMatches => 'No matches';

  @override
  String get vPrevMatch => 'Previous match';

  @override
  String get vNextMatch => 'Next match';

  @override
  String get vListTruncated => 'The list is cut at the computer limit.';

  @override
  String get vFolderEmpty => 'This folder is empty.';

  @override
  String get vEdit => 'Edit';

  @override
  String get vSaved => 'Saved';

  @override
  String get vDiscardEditsTitle => 'Discard your edits?';

  @override
  String get vDiscardEditsBody => 'The changes you typed are not saved.';

  @override
  String get vKeepEditing => 'Keep editing';

  @override
  String get vDiscard => 'Discard';

  @override
  String get vFileTooBigPhone => 'This file is too large for the phone.';

  @override
  String get vFileBinary => 'Binary file, cannot show it.';

  @override
  String get vFileImage => 'Image file, open it on the computer.';

  @override
  String vFileTooLarge(String size) {
    return 'File is $size, too large to open here.';
  }

  @override
  String get vFileNotUtf8 =>
      'This file is not UTF-8 text, so it is read-only on the computer.';

  @override
  String get vFileChangedOnDisk =>
      'This file changed on the computer. Your edits were not saved.';

  @override
  String get vCopied => 'Copied';

  @override
  String get vCopyMine => 'Copy my text';

  @override
  String get vReloadDiscard => 'Reload, drop my edits';

  @override
  String get vDiffBinary => 'Binary file, no text diff.';

  @override
  String get vDiffTooLarge => 'The diff is too large to show.';

  @override
  String get vDiffEmpty => 'No differences.';

  @override
  String vUnchangedLines(int count) {
    return '$count unchanged lines';
  }

  @override
  String get vChangesClean => 'No changes. The working tree is clean.';

  @override
  String vStaged(int count) {
    return 'Staged ($count)';
  }

  @override
  String vUnstaged(int count) {
    return 'Changes ($count)';
  }

  @override
  String get vStageAll => 'Stage all';

  @override
  String get vUnstageAll => 'Unstage all';

  @override
  String get vStage => 'Stage';

  @override
  String get vUnstage => 'Unstage';

  @override
  String get vDiscardChanges => 'Discard changes';

  @override
  String get vDetachedHead => 'Detached HEAD';

  @override
  String get vCommitMessage => 'Commit message';

  @override
  String get vCommit => 'Commit';

  @override
  String get vCommitted => 'Committed';

  @override
  String get vNoCommits => 'No commits yet.';

  @override
  String get vBranches => 'Branches';

  @override
  String get vCommitDetail => 'Commit';

  @override
  String vFilesChanged(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count files changed',
      one: '1 file changed',
    );
    return '$_temp0';
  }

  @override
  String get vLocalBranches => 'Local';

  @override
  String get vRemoteBranches => 'Remote';

  @override
  String get vTags => 'Tags';

  @override
  String get vFetch => 'Fetch';

  @override
  String get vFetched => 'Fetched';

  @override
  String get vNewBranch => 'New branch';

  @override
  String get vBranchName => 'Branch name';

  @override
  String vBranchFrom(String base) {
    return 'Created from $base';
  }

  @override
  String get vCreate => 'Create';

  @override
  String vBranchCreated(String name) {
    return 'Created $name';
  }

  @override
  String get vUpdateBranch => 'Update (fast-forward)';

  @override
  String get vUpdated => 'Updated';

  @override
  String get vDeleteBranch => 'Delete';

  @override
  String get vUpstreamGone => 'upstream gone';

  @override
  String get vPushAction => 'Push...';

  @override
  String vPushTitle(String branch) {
    return 'Push $branch';
  }

  @override
  String vPushTarget(String target) {
    return 'To $target';
  }

  @override
  String vPushOutgoing(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count commits to send',
      one: '1 commit to send',
      zero: 'Nothing new to send',
    );
    return '$_temp0';
  }

  @override
  String get vPushNewBranch => 'Creates a new branch on the remote.';

  @override
  String get vAndMore => 'and more...';

  @override
  String get vPushed => 'Pushed';

  @override
  String get vRunNoConfigs =>
      'No run configuration for this project. Create one on the computer.';

  @override
  String get vRunConfig => 'Configuration';

  @override
  String get vRunDevice => 'Device';

  @override
  String get vRunStart => 'Run';

  @override
  String get vRunHotReload => 'Hot reload';

  @override
  String get vRunRestart => 'Restart';

  @override
  String get vRunStop => 'Stop';

  @override
  String get vRunNoLog => 'No log yet';

  @override
  String get pushFixedApkTitle => 'APK ready to install';

  @override
  String get pushFixedApkBody => 'Tap to download it on this Wi-Fi.';

  @override
  String get pushActionInstall => 'Download and install';

  @override
  String get apkTitle => 'Install build';

  @override
  String get apkReady =>
      'Download this build over the same Wi-Fi and open the installer.';

  @override
  String get apkStart => 'Download and install';

  @override
  String get apkDownloading => 'Downloading';

  @override
  String apkDownloadingPercent(int percent) {
    return 'Downloading $percent%';
  }

  @override
  String get apkVerifying => 'Checking SHA-256';

  @override
  String get apkInstalling => 'Opening the installer';

  @override
  String get apkStarted => 'Installer opened. Confirm there to finish.';

  @override
  String get apkNeedPermission =>
      'Allow Orrery Remote to install unknown apps, then come back here.';

  @override
  String get apkOpenSettings => 'Open settings';

  @override
  String get apkRetry => 'Try again';

  @override
  String get apkCancel => 'Cancel';

  @override
  String get apkClose => 'Close';

  @override
  String get apkErrExpired =>
      'This link expired. Send the build again from the computer.';

  @override
  String get apkErrLan => 'Join the same Wi-Fi as the computer to download.';

  @override
  String get apkErrInterrupted => 'The download was interrupted. Try again.';

  @override
  String get apkErrSpace => 'Not enough free space on this phone.';

  @override
  String get apkErrSize =>
      'The file size does not match the offer. Download stopped.';

  @override
  String get apkErrSha =>
      'The file failed the SHA-256 check. It was deleted and not installed.';

  @override
  String get apkErrInstall => 'Could not open the installer.';

  @override
  String get apkErrInvalid => 'This offer is not valid.';

  @override
  String get runLogTitle => 'Log';

  @override
  String get runLogOpen => 'Full log';

  @override
  String get runLogEmpty => 'No log lines yet';

  @override
  String get runLogUnsupported =>
      'This computer does not serve the Run log. Update Orrery on the computer.';

  @override
  String get runLogGap => 'Older lines were dropped';

  @override
  String get runLogAll => 'All';

  @override
  String get runLogSendCrash => 'Send crash to agent';

  @override
  String get runLogNoAgent => 'No agent pane is open for this project';

  @override
  String get runLogPickAgent => 'Send the crash to which agent?';

  @override
  String get runLogCrashPrompt =>
      'The app crashed while running. Please read this crash log and fix the cause:';

  @override
  String get runLogCrashFilled =>
      'Crash filled into the input box. Nothing was sent.';

  @override
  String get lockReason => 'Unlock Orrery Remote';

  @override
  String get lockTitle => 'Orrery Remote is locked';

  @override
  String get lockBody =>
      'Verify with fingerprint, face or your phone\'s screen lock to continue.';

  @override
  String get lockUnlock => 'Unlock';

  @override
  String get lockCancelled => 'Verification was cancelled.';

  @override
  String get lockFailed => 'Verification failed. Try again.';

  @override
  String get lockNoCredentials =>
      'This phone has no screen lock. Set a PIN, pattern, password or fingerprint in the system settings.';

  @override
  String get lockOpenSecurity => 'Open security settings';

  @override
  String get lockTurnOff => 'Turn off app lock';

  @override
  String get lockTurnOffTitle => 'Turn off app lock?';

  @override
  String get lockTurnOffWarn =>
      'Anyone who holds this phone can then open your sessions and terminals.';

  @override
  String get lockSettingsTitle => 'App lock';

  @override
  String get lockSwitch => 'Require verification';

  @override
  String get lockSwitchHint => 'Fingerprint, face or the phone screen lock.';

  @override
  String get lockAfter => 'Ask again after';

  @override
  String get lockEveryOpen => 'Every time the app opens';

  @override
  String get lockMinutes15 => '15 minutes';

  @override
  String get lockHour1 => '1 hour (default)';

  @override
  String get lockHours4 => '4 hours';

  @override
  String get lockSaveFailed => 'Could not save the setting.';

  @override
  String get homeTitle => 'My computers';

  @override
  String get homeConnected => 'Connected';

  @override
  String get homeDuplicates => 'Same name';

  @override
  String idleCount(int count) {
    return '$count idle';
  }

  @override
  String pairedOn(String date) {
    return 'Paired $date';
  }

  @override
  String cleanOld(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Remove $count old copies',
      one: 'Remove 1 old copy',
    );
    return '$_temp0';
  }

  @override
  String get cleanOldTitle => 'Remove old copies?';

  @override
  String cleanOldBody(int count) {
    return 'This phone forgets $count copies that share a name with a newer one. The newer one stays.';
  }

  @override
  String get cleanOldDone => 'Old copies removed.';

  @override
  String get pairNewMachine => 'Pair a new computer';

  @override
  String get enterCodeManual => 'Enter code manually';

  @override
  String get pairTabScan => 'Scan QR';

  @override
  String get pairTabCode => 'Enter code';

  @override
  String get pairScanTitle => 'Point the camera at the QR code';

  @override
  String get pairE2eTitle => 'End-to-end encrypted';

  @override
  String get pairE2eBody =>
      'This phone and the computer share a Noise key. The relay only carries encrypted bytes.';

  @override
  String get pairCodeLabel => 'Pairing code from the computer';

  @override
  String get pairCodeField => 'Pairing code';

  @override
  String get pairCodeSubmit => 'Pair';

  @override
  String get chipWaiting => 'Waiting for you';

  @override
  String monFilterAll(int count) {
    return 'All $count';
  }

  @override
  String monFilterRunning(int count) {
    return 'Running $count';
  }

  @override
  String monFilterWaiting(int count) {
    return 'Waiting $count';
  }

  @override
  String monFilterIdle(int count) {
    return 'Idle $count';
  }

  @override
  String get monFilterEmpty => 'No session in this filter';

  @override
  String get viewModeToCompact => 'Group by state';

  @override
  String get viewModeToCards => 'Show as cards';

  @override
  String get viewModeToGrid => 'Show all panes in a grid';

  @override
  String get viewModeToSingle => 'Show one pane at a time';

  @override
  String get detailSubagents => 'Sub-agents';

  @override
  String detailStarted(String time) {
    return 'Since $time';
  }

  @override
  String get detailOpenTerminal => 'Open terminal';

  @override
  String get detailNotInWorkspace =>
      'This session is not open in the Workspace';

  @override
  String get detailTool => 'Running tool';

  @override
  String get detailWaiting => 'Waiting for';

  @override
  String get detailContext => 'Context';

  @override
  String get detailNoSubagents => 'No sub-agents';

  @override
  String get wsTitle => 'Workspace';

  @override
  String get wsOpenFull => 'Open full screen';

  @override
  String wsPaneHint(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count panes in this tab',
      one: '1 pane in this tab',
    );
    return '$_temp0, swipe to switch';
  }

  @override
  String get wsNoTabs => 'No tab open';

  @override
  String get wsAllTabs => 'All';

  @override
  String paneSheetTitle(String tab) {
    return 'Panes in tab $tab';
  }

  @override
  String get paneSheetOpen => 'Switch pane';

  @override
  String diffAdded(int count) {
    return '$count added';
  }

  @override
  String diffRemoved(int count) {
    return '$count removed';
  }

  @override
  String fileLines(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lines',
      one: '1 line',
    );
    return '$_temp0';
  }

  @override
  String get fileReadOnly => 'read only';

  @override
  String get fileEditing => 'editing';

  @override
  String get fileUnsaved => 'Unsaved';

  @override
  String get navSettings => 'Settings';

  @override
  String get settingsTitle => 'Settings';

  @override
  String get settingsSecurity => 'Security';

  @override
  String get settingsAppearance => 'Appearance';

  @override
  String get settingsLanguage => 'Language';

  @override
  String get settingsTheme => 'Theme';

  @override
  String get settingsFollowsMachine => 'Follows the computer';

  @override
  String get switchMachineTitle => 'Switch computer';

  @override
  String get switchMachineTooltip => 'Switch computer';

  @override
  String get switchMachineCurrent => 'Current';

  @override
  String get settingsFollowDesktop => 'Follow the computer';

  @override
  String get settingsFollowDesktopHint =>
      'Use the theme and language of the computer you are viewing. Off keeps the phone own settings.';

  @override
  String get settingsFollowsPhone => 'Phone default';

  @override
  String allWaitingStrip(int count) {
    return '$count waiting on you';
  }

  @override
  String get allInboxTitle => 'Waiting on you';

  @override
  String get allInboxStale => 'Old data, open the pane to refresh';

  @override
  String get allInboxOpenPane => 'Open pane';

  @override
  String get allInboxMore => 'Show more';

  @override
  String get allInboxLess => 'Show less';

  @override
  String get settingsAbout => 'About';

  @override
  String get settingsAppName => 'Orrery Remote';

  @override
  String get settingsAppHint => 'Remote for the Orrery app on your computer';

  @override
  String get settingsMachine => 'Connected computer';

  @override
  String get lockShortEvery => 'Always';

  @override
  String get lockShortMinutes15 => '15 min';

  @override
  String get lockShortHour1 => '1 hour';

  @override
  String get lockShortHours4 => '4 hours';

  @override
  String get settingsPushHint =>
      'Choose which events reach this phone. The computer sends them while the app is closed.';

  @override
  String get actTitle => 'Recent activity';

  @override
  String get actEmpty => 'No activity yet';

  @override
  String get actStarted => 'Session started';

  @override
  String get actEnded => 'Session ended';

  @override
  String get actRenamed => 'Renamed';

  @override
  String get actStatus => 'Status changed';

  @override
  String get actCleared => 'Context cleared';

  @override
  String get actCompacted => 'Compacted';

  @override
  String get actAgentStarted => 'Sub-agent started';

  @override
  String get actAgentDone => 'Sub-agent finished';

  @override
  String get actAgentFailed => 'Sub-agent failed';

  @override
  String get actAgentCancelled => 'Sub-agent cancelled';

  @override
  String get actTool => 'Tool';

  @override
  String get actToolFailed => 'Tool failed';

  @override
  String get actTurnStarted => 'Turn started';

  @override
  String get actTurnDone => 'Turn finished';

  @override
  String get actTurnFailed => 'Turn failed';

  @override
  String get actTurnStopped => 'Turn interrupted';

  @override
  String get actSensitive => 'Sensitive action';

  @override
  String get pushGroupWaiting => 'Session waiting for you';

  @override
  String get pushGroupDone => 'Session finished';

  @override
  String get pushGroupError => 'Error or unexpected exit';

  @override
  String get pushPauseTitle => 'Pause notifications for 1 hour?';

  @override
  String get pushPauseBody =>
      'You will not get alerts from your computers for the next hour.';

  @override
  String get pushPauseAction => 'Pause';

  @override
  String get pushPauseCancel => 'Cancel';

  @override
  String pushPausedTitle(String time) {
    return 'Notifications paused until $time';
  }

  @override
  String get pushResumeBody => 'Turn them back on now?';

  @override
  String get pushResumeAction => 'Turn on';

  @override
  String get settingsThemeSystem => 'Follows the phone';

  @override
  String get settingsThemeLight => 'Light';

  @override
  String get settingsThemeDark => 'Dark';

  @override
  String get durationLessThanMinute => '<1m';

  @override
  String durationSeconds(int n) {
    return '${n}s';
  }

  @override
  String durationMinutes(int n) {
    return '${n}m';
  }

  @override
  String durationHours(int n) {
    return '${n}h';
  }

  @override
  String durationDays(int n) {
    return '${n}d';
  }

  @override
  String get chatInbox => 'Inbox';

  @override
  String chatWaitingGroup(int n) {
    return 'Waiting for you, $n';
  }

  @override
  String get chatRecentGroup => 'Recent';

  @override
  String get chatNoSessions => 'No sessions yet.';

  @override
  String get chatNoMatch => 'No session matches.';

  @override
  String get chatSearch => 'Search';

  @override
  String get chatSearchHint => 'Search sessions';

  @override
  String get chatMoreTitle => 'More';

  @override
  String get chatNewSession => 'New session';

  @override
  String get chatNewShell => 'New shell';

  @override
  String get chatNewAdvanced => 'More options';

  @override
  String get chatWhere => 'In';

  @override
  String get chatTools => 'Files, git, run';

  @override
  String get chatPaneActions => 'Pane';

  @override
  String get chatSession => 'Session';

  @override
  String get chatPlus => 'Add';

  @override
  String get chatViewTerminal => 'View terminal';

  @override
  String get chatViewChat => 'View chat';

  @override
  String get chatOpenTerminal => 'open terminal';

  @override
  String get chatGone => 'This session is closed.';

  @override
  String get chatHello => 'Hello';

  @override
  String chatAgentAt(String agent, String project) {
    return '$agent in $project';
  }

  @override
  String chatMessage(String agent) {
    return 'Message $agent';
  }

  @override
  String chatReplyTo(String agent) {
    return 'Reply to $agent';
  }

  @override
  String get chatChipSummary => 'Sum up the project';

  @override
  String get chatChipTest => 'Run the tests';

  @override
  String get chatChipGit => 'Show git status';

  @override
  String get chatChipTypecheck => 'Fix typecheck errors';

  @override
  String get chatSend => 'Send';

  @override
  String get chatStop => 'Stop';

  @override
  String get chatStopped => 'Esc sent';

  @override
  String get chatUnsent => 'Not sent';

  @override
  String get chatResend => 'Send again';

  @override
  String get chatOlder => 'Load older';

  @override
  String get chatWorking => 'Working';

  @override
  String get chatCopy => 'Copy';

  @override
  String get chatCopied => 'Copied';

  @override
  String get chatCutMore => 'Full text in the terminal';

  @override
  String chatMore(int n) {
    return '$n more';
  }

  @override
  String chatMoreFiles(int n) {
    return '$n more files';
  }

  @override
  String chatFilesEdited(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Edited $n files',
      one: 'Edited 1 file',
    );
    return '$_temp0';
  }

  @override
  String get chatVerbEdit => 'Edit';

  @override
  String get chatVerbRun => 'Run';

  @override
  String get chatVerbRead => 'Read';

  @override
  String get chatVerbSearch => 'Search';

  @override
  String get chatVerbWeb => 'Web';

  @override
  String get chatVerbAgent => 'Agent';

  @override
  String get chatLiveEdit => 'Editing';

  @override
  String get chatLiveRun => 'Running';

  @override
  String get chatLiveRead => 'Reading';

  @override
  String get chatLiveSearch => 'Searching';

  @override
  String get chatLiveWeb => 'Browsing';

  @override
  String get chatLiveAgent => 'Running an agent';

  @override
  String chatSumEdit(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'edited $n times',
      one: 'edited 1 time',
    );
    return '$_temp0';
  }

  @override
  String chatSumRun(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'ran $n commands',
      one: 'ran 1 command',
    );
    return '$_temp0';
  }

  @override
  String chatSumRead(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'read $n files',
      one: 'read 1 file',
    );
    return '$_temp0';
  }

  @override
  String chatSumSearch(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'searched $n times',
      one: 'searched 1 time',
    );
    return '$_temp0';
  }

  @override
  String chatSumWeb(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n web lookups',
      one: '1 web lookup',
    );
    return '$_temp0';
  }

  @override
  String chatSumAgent(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n agents',
      one: '1 agent',
    );
    return '$_temp0';
  }

  @override
  String chatSumOther(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n other tools',
      one: '1 other tool',
    );
    return '$_temp0';
  }

  @override
  String get chatSumNone => 'Tools';

  @override
  String get chatSysStop => 'Stopped';

  @override
  String get chatSysError => 'API error';

  @override
  String get chatSysLimit => 'Hit the limit';

  @override
  String get chatSysCompact => 'Compacted';

  @override
  String get chatAskPermission => 'Allow this?';

  @override
  String get chatAskChoose => 'Pick one';

  @override
  String chatPicked(String label) {
    return 'Picked $label';
  }

  @override
  String chatSent(String label) {
    return 'Sent $label';
  }

  @override
  String get chatUndo => 'Undo';

  @override
  String get chatReconnecting => 'Reconnecting';

  @override
  String chatReconnectingQueued(int n) {
    return 'Reconnecting, $n bytes not sent';
  }

  @override
  String get chatRejoined => 'Reconnected';

  @override
  String get chatOffline => 'Offline';

  @override
  String chatQueued(int n) {
    return 'Not sent yet: $n bytes';
  }

  @override
  String termUnsent(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n characters not sent',
      one: '1 character not sent',
    );
    return '$_temp0';
  }

  @override
  String get termSendUnsent => 'Send';

  @override
  String get termDropUnsent => 'Drop';

  @override
  String chatSlow(int n) {
    return 'Slow $n ms';
  }

  @override
  String get chatNoNet => 'No network';

  @override
  String chatContext(int n) {
    return 'Context $n%';
  }

  @override
  String pairConfirmTitle(String name) {
    return 'Pair with $name?';
  }

  @override
  String get pairConfirmSourceUsb => 'Via USB cable';

  @override
  String get pairConfirmSourceDevice => 'Via USB cable or an app on this phone';

  @override
  String get pairConfirmAddressUsb => 'Over USB cable';

  @override
  String get pairConfirmSourceWeb => 'Opened from a web page';

  @override
  String pairConfirmAddress(String ip) {
    return 'Address $ip';
  }

  @override
  String get pairConfirmAction => 'Pair';

  @override
  String get pairInvalidCode => 'Invalid pairing code';

  @override
  String get pairWrongNetwork =>
      'This code is not on the current Wi-Fi network';

  @override
  String get clipSendTitle => 'Send clipboard to computer';

  @override
  String get clipSendHint =>
      'Copies the text you copied on this phone into the computer clipboard, only when you tap';

  @override
  String get clipSent => 'Sent to the computer clipboard';

  @override
  String get clipEmpty => 'The phone clipboard has no text';

  @override
  String get clipTooLarge => 'The text is over 64 KB';

  @override
  String get clipSecret => 'Looks like a secret, blocked';

  @override
  String get clipDenied => 'The computer does not allow remote control';

  @override
  String get clipFailed => 'Could not send the clipboard';

  @override
  String get clipReceived => 'Copied the computer clipboard to this phone';

  @override
  String get mediaPhoto => 'Add a photo';

  @override
  String get mediaTakePhoto => 'Take a photo';

  @override
  String get mediaChoosePhoto => 'Choose from gallery';

  @override
  String get mediaSending => 'Sending the photo...';

  @override
  String get mediaSent =>
      'Photo saved in the project, path added to the message';

  @override
  String get mediaMicHold => 'Hold to speak';

  @override
  String get mediaMicHint =>
      'Hold the mic button and speak. The text goes into the box, nothing is sent.';

  @override
  String get mediaMicListening => 'Listening...';

  @override
  String get mediaMicDenied =>
      'Microphone access is off. Allow it in the phone settings.';

  @override
  String get mediaMicUnavailable =>
      'Speech recognition is not available on this phone';

  @override
  String get mediaMicRefused => 'Online speech recognition was not allowed';

  @override
  String get mediaOnlineTitle => 'Use online speech recognition?';

  @override
  String get mediaOnlineBody =>
      'This phone has no offline speech pack for this language, so your voice would go to the speech service of your phone. You are asked only once.';

  @override
  String get mediaOnlineAllow => 'Allow';

  @override
  String get mediaCameraDenied =>
      'Camera access is off. Allow it in the phone settings.';

  @override
  String get mediaErrUnsupported => 'This image format is not supported';

  @override
  String get mediaErrTooLarge => 'The image is over 8 MB';

  @override
  String get mediaErrBusy => 'A photo is already being sent';

  @override
  String get mediaErrOffline => 'Lost the connection while sending. Try again.';

  @override
  String get mediaErrDenied =>
      'The computer does not accept photos. Update Orrery on the computer and allow remote control.';

  @override
  String get mediaErrInterrupted => 'The upload was interrupted. Try again.';

  @override
  String get mediaErrFailed => 'Could not send the photo';

  @override
  String get mediaIgnoreTitle => 'Add .orrery/inbox/ to .gitignore?';

  @override
  String get mediaIgnoreBody =>
      'Photos are saved in the project folder .orrery/inbox/. Add it to .gitignore so they are not committed.';

  @override
  String get mediaIgnoreAdd => 'Add';

  @override
  String get mediaIgnoreSkip => 'Not now';

  @override
  String get mediaIgnoreDone => '.gitignore updated';

  @override
  String get mediaIgnoreAlready => '.gitignore already covers it';

  @override
  String get queueTitle => 'Answer one by one';

  @override
  String queueOpen(int n) {
    return 'Waiting for you ($n)';
  }

  @override
  String queueCounter(int i, int n) {
    return '$i / $n';
  }

  @override
  String queueWaited(String time) {
    return 'Waiting $time';
  }

  @override
  String get queueReplyHint => 'Type your reply';

  @override
  String get queueSend => 'Send';

  @override
  String get queueSkip => 'Skip';

  @override
  String get queueSnooze => 'Snooze';

  @override
  String queueSnoozeMinutes(int n) {
    return '$n minutes';
  }

  @override
  String get queueSnoozeHour => '1 hour';

  @override
  String queueSnoozed(int n) {
    return 'Snoozed for $n minutes';
  }

  @override
  String get queueOpenPane => 'Open pane';

  @override
  String queuePending(String label) {
    return 'Sending: $label';
  }

  @override
  String get queueSent => 'Sent';

  @override
  String get queueStale => 'The question changed';

  @override
  String get queueStaleReload => 'Show the new question';

  @override
  String get queueGone => 'Answered on the computer';

  @override
  String get queueDone => 'All done, nothing is waiting for you';

  @override
  String queueSkippedCount(int n) {
    return 'Skipped $n';
  }

  @override
  String get queueReview => 'Review skipped';

  @override
  String get queueBack => 'Back';

  @override
  String get queueNoChoice => 'Choose in the pane';

  @override
  String get queueHint => 'Swipe left to skip, right to snooze 15 minutes';

  @override
  String get queueHintSkip => 'Swipe left to skip';

  @override
  String queueMore(int n) {
    return '$n more waiting';
  }

  @override
  String get queueHide => 'Hide';

  @override
  String get queueErrNotWaiting => 'This pane is no longer waiting';

  @override
  String get queueErrUseMenu => 'This question has choices now, open the pane';

  @override
  String get promptsStrip => 'Saved prompts';

  @override
  String get promptsAdd => 'New prompt';

  @override
  String get promptsEditTitle => 'Edit prompt';

  @override
  String get promptsEdit => 'Edit';

  @override
  String get promptsDelete => 'Delete';

  @override
  String get promptsSave => 'Save';

  @override
  String get promptsFieldTitle => 'Title';

  @override
  String get promptsFieldBody => 'Prompt text';

  @override
  String get promptsScopeAll => 'All projects';

  @override
  String get promptsScopeHere => 'This project';

  @override
  String get promptsDeleteTitle => 'Delete this prompt?';

  @override
  String get promptsDeleteBody => 'It is removed on the computer too.';

  @override
  String promptsHidden(int count) {
    return '$count on the computer only';
  }

  @override
  String promptsMore(int count) {
    return '$count more on the computer';
  }

  @override
  String get promptsRetry => 'Prompts did not load, tap to retry';

  @override
  String promptsMissing(String names) {
    return 'Left as written: $names';
  }

  @override
  String get promptsTooLong =>
      'Not enough room in the message box for this prompt';

  @override
  String get promptsSaved => 'Prompt saved';

  @override
  String get promptsDeleted => 'Prompt deleted';

  @override
  String get promptsErrSecret =>
      'This looks like it holds a secret. Keep it on the computer.';

  @override
  String get promptsErrTitle =>
      'The title is empty or longer than 80 characters';

  @override
  String get promptsErrBody =>
      'The text is empty or longer than 4000 characters';

  @override
  String get promptsErrFull => 'The library is full (200 prompts)';

  @override
  String get promptsErrNotFound => 'This prompt is gone';

  @override
  String get promptsErrIo => 'The computer could not save it';

  @override
  String awayTitle(String time, String ago) {
    return 'Since $time ($ago ago)';
  }

  @override
  String awayDone(int n) {
    return 'Done $n';
  }

  @override
  String awayWaiting(int n) {
    return 'Waiting for you $n';
  }

  @override
  String awayFailed(int n) {
    return 'Failed $n';
  }

  @override
  String awayAgentsDone(int n) {
    return 'Sub-agents done $n';
  }

  @override
  String awayAgentsFailed(int n) {
    return 'Sub-agents failed $n';
  }

  @override
  String awayCompact(int n) {
    return 'Compact $n';
  }

  @override
  String get awaySeen => 'Seen';

  @override
  String get awayPartial => 'Numbers may be incomplete';

  @override
  String get queueMaybeSent =>
      'It may have been sent. Send again only if it did not arrive.';

  @override
  String connPhoneOffline(String name) {
    return '$name: this phone has no network.';
  }

  @override
  String connLinkDown(String name, String reason) {
    return '$name: $reason';
  }

  @override
  String connUnreachable(String name) {
    return 'Cannot reach $name.';
  }

  @override
  String connSilent(String name) {
    return '$name accepted the connection but is not answering commands. Open the Orrery window on that computer.';
  }

  @override
  String offlineRetryIn(int seconds, int attempt) {
    return 'Reconnecting in ${seconds}s, attempt $attempt';
  }

  @override
  String get offlineReconnecting => 'Reconnecting...';

  @override
  String offlineDataAge(String age) {
    return 'Data is $age old';
  }

  @override
  String pushTitleWithMachine(String machine, String title) {
    return '$machine: $title';
  }

  @override
  String get readOpen => 'Read';

  @override
  String get readOpenHint => 'Read the output as plain text';

  @override
  String get readTitle => 'Read mode';

  @override
  String get readBack => 'Back to terminal';

  @override
  String get readSearch => 'Search';

  @override
  String get readNoMatch => 'No match';

  @override
  String get readPrev => 'Previous match';

  @override
  String get readNext => 'Next match';

  @override
  String get readJumpError => 'Jump to error';

  @override
  String get readNoError => 'No error line';

  @override
  String get readCopyAll => 'Copy all';

  @override
  String get readCopied => 'Copied';

  @override
  String get readEmpty => 'Nothing to read yet';

  @override
  String readLastLines(int n) {
    return 'Last $n lines';
  }

  @override
  String readMatchCount(int i, int n) {
    return '$i of $n';
  }

  @override
  String get termKeysLabel => 'Terminal keys';

  @override
  String get shareTitle => 'Share to a session';

  @override
  String get sharePreview => 'Preview';

  @override
  String get shareMachine => 'Computer';

  @override
  String get sharePane => 'Session';

  @override
  String get shareOffline => 'Offline';

  @override
  String get shareConnecting => 'Connecting';

  @override
  String get shareNoMachine => 'No paired computer yet';

  @override
  String get shareNoPane => 'No session to insert into on this computer';

  @override
  String get shareInsert => 'Insert';

  @override
  String get shareHint => 'Goes into the input box. Nothing is sent.';

  @override
  String get shareInserted => 'Inserted, not sent';

  @override
  String get shareImage => 'Image';

  @override
  String get shareNoUpload => 'This computer cannot receive images';

  @override
  String shareSecretFound(int n) {
    return '$n possible secrets found';
  }

  @override
  String get shareSecretDrop => 'Remove';

  @override
  String shareTruncated(int kb) {
    return 'Cut to $kb KB';
  }

  @override
  String get shareTooLarge => 'Too large to share';

  @override
  String get shareUnsupported => 'This content type is not supported';

  @override
  String get shareEmpty => 'Nothing to share';

  @override
  String get reviewHint => 'Short note for the agent';

  @override
  String reviewLineTitle(int line) {
    return 'Line $line';
  }

  @override
  String reviewOldLineTitle(int line) {
    return 'Old line $line';
  }

  @override
  String get reviewSave => 'Save';

  @override
  String get reviewRemove => 'Remove comment';

  @override
  String reviewCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count comments',
      one: '1 comment',
    );
    return '$_temp0';
  }

  @override
  String get reviewSend => 'Send to agent';

  @override
  String get reviewNotSent =>
      'Not sent yet. Press send to give it to the agent.';

  @override
  String get reviewPromptHead => 'Please address these review comments:';

  @override
  String get reviewMark => 'Mark as reviewed';

  @override
  String get reviewUnmark => 'Remove reviewed mark';

  @override
  String get reviewSeen => 'Reviewed';

  @override
  String reviewPage(int index, int total) {
    return '$index of $total';
  }

  @override
  String reviewHunkShow(int count) {
    return 'Show $count lines';
  }

  @override
  String get reviewNoChat =>
      'This agent has no chat view. Open its chat first.';

  @override
  String reviewLeft(int count) {
    return '$count left for the next send';
  }

  @override
  String get reviewPickAgent => 'Send the review to which agent?';

  @override
  String get reviewHasComment => 'Has comment';

  @override
  String get sleepTitle => 'Sleep mode';

  @override
  String get sleepHint => 'Quiet alerts at night, still recorded.';

  @override
  String get sleepStart => 'Starts';

  @override
  String get sleepEnd => 'Ends';

  @override
  String get sleepKeepWaiting => 'Still alert on permission waits';

  @override
  String get sleepKeepError => 'Still alert on errors';

  @override
  String get sleepQuietChannel => 'Quiet alerts';

  @override
  String get sleepDigestChannel => 'Morning digest';

  @override
  String get sleepDigestTitle => 'Morning digest';

  @override
  String sleepDigestBody(String parts) {
    return 'Last night: $parts';
  }

  @override
  String sleepPartDone(int count) {
    return '$count done';
  }

  @override
  String sleepPartError(int count) {
    return '$count failed';
  }

  @override
  String sleepPartWaiting(int count) {
    return '$count waiting for you';
  }

  @override
  String get updTitle => 'Updates';

  @override
  String updVersion(String v) {
    return 'Version $v';
  }

  @override
  String get updCheck => 'Check for updates';

  @override
  String get updChecking => 'Checking';

  @override
  String get updUpToDate => 'You have the latest version.';

  @override
  String get updOffline => 'No connection. Try again.';

  @override
  String get updFailed => 'Could not check. Try again.';

  @override
  String updAvailable(String v) {
    return 'Version $v is available';
  }

  @override
  String get updInstall => 'Download and install';

  @override
  String get updNoApk => 'This release has no Android file.';

  @override
  String get updNoDigest =>
      'This file has no checksum, so it is not installed.';

  @override
  String updDownloading(int percent) {
    return 'Downloading $percent%';
  }

  @override
  String get updErrNetwork => 'Could not reach GitHub. Try again.';

  @override
  String get updDismiss => 'Dismiss';

  @override
  String get qdTitle => 'Test devices';

  @override
  String get qdNoAdb => 'adb is not set up on the computer.';

  @override
  String get qdNoDevices =>
      'No test device online. Plug one in over USB or connect it in Devices on the computer.';

  @override
  String get qdNoApps =>
      'No build yet. Run the app once from Run on the computer.';

  @override
  String get qdApp => 'Build';

  @override
  String get qdOnline => 'Online';

  @override
  String get qdNotReady => 'Not ready';

  @override
  String get qdEmulator => 'Emulator';

  @override
  String get qdInstall => 'Install latest';

  @override
  String get qdLaunch => 'Open app';

  @override
  String get qdShot => 'Screenshot';

  @override
  String get qdClear => 'Clear data';

  @override
  String get qdReinstall => 'Reinstall';

  @override
  String get qdLog => 'Run log';

  @override
  String get qdLocked =>
      'Only a phone with Full access can control test devices. Change it in Settings, Remote on the computer.';

  @override
  String get qdNoShot => 'No screenshot yet';

  @override
  String qdShotAt(String time) {
    return 'Taken at $time';
  }

  @override
  String qdShotLabel(String device) {
    return 'Latest screenshot of $device';
  }

  @override
  String get qdOpened => 'App opened';

  @override
  String get qdDone => 'Done';

  @override
  String get qdAuthFailed => 'Not confirmed on this phone.';

  @override
  String qdActionOn(String action, String device) {
    return '$action, $device';
  }

  @override
  String get qdErrNotConnected => 'The device is not connected.';

  @override
  String get qdErrNoApk => 'This build has no APK to install.';

  @override
  String get qdErrNoLauncher => 'The app has no launch screen.';

  @override
  String get qdErrLaunch => 'The app did not open.';

  @override
  String get qdErrSecure => 'The screen is protected and cannot be captured.';

  @override
  String get qdErrCapture => 'Could not take a screenshot.';

  @override
  String get qdErrSignature =>
      'Signature differs from the installed app. Use Reinstall.';

  @override
  String get qdErrStorage => 'The device is out of storage.';

  @override
  String get qdErrDowngrade => 'The installed version is newer. Use Reinstall.';

  @override
  String get qdErrUnauthorized => 'Allow USB debugging on the device first.';

  @override
  String get qdErrAdb => 'adb is not available on the computer.';

  @override
  String qdErrAction(String code) {
    return 'The action failed ($code).';
  }

  @override
  String get bootFailedTitle => 'Could not start';

  @override
  String get bootFailedBody =>
      'Orrery Remote did not finish starting. Try again.';

  @override
  String get bootRetry => 'Try again';

  @override
  String get msTitle => 'Machine status';

  @override
  String get msNoMachines => 'No paired machine.';

  @override
  String get msNoProjects => 'No project open on this machine.';

  @override
  String msAhead(int count) {
    return '$count commits ahead';
  }

  @override
  String msBehind(int count) {
    return '$count commits behind';
  }

  @override
  String msHandoffLine(String name, String time) {
    return '$name, $time ago';
  }

  @override
  String msPipeline(int count) {
    return 'Pipeline: $count phases left';
  }

  @override
  String get msOpenHandoff => 'Open handoff on this machine';

  @override
  String get msNeedFull => 'Needs Full access for this phone.';

  @override
  String get msPickPane => 'Pick a pane';

  @override
  String get msPrefilled =>
      'Filled in on the computer. Press Enter there to run.';

  @override
  String get apkViaWifi => 'Via Wi-Fi';

  @override
  String get apkViaRelay => 'Via relay';

  @override
  String apkVersionLine(String v) {
    return 'Version $v';
  }

  @override
  String get apkErrRelay =>
      'Could not reach the computer through the relay. Try again.';

  @override
  String get chatManageMachines => 'Manage computers';

  @override
  String get chatReplyOpen => 'Reply';

  @override
  String get roleViewOnly => 'This phone is view only';

  @override
  String get roleNeedFull => 'Needs Full access on the computer';

  @override
  String get roleNeedFullShell =>
      'Messages starting with ! need Full access on the computer';

  @override
  String get roleNoChat => 'Needs Chat access on the computer';

  @override
  String get pushAlertsChannel => 'Alerts';

  @override
  String get pushFixedClashTitle => 'Files touched across projects';

  @override
  String get pushFixedClashBody =>
      'Two projects edited the same file. Open Orrery on the computer.';

  @override
  String get pushFixedCrashTitle => 'App crashed on a test device';

  @override
  String get pushFixedCrashBody => 'Open Orrery to see the crash.';

  @override
  String get pipTitle => 'Pipeline and work packages';

  @override
  String get pipEmpty =>
      'No pipeline or work package in the projects of open panes.';

  @override
  String get pipColWaiting => 'Waiting';

  @override
  String get pipColRunning => 'Running';

  @override
  String get pipColTodo => 'To do';

  @override
  String get pipColDone => 'Done';

  @override
  String pipReasonGate(String note) {
    return 'Gate $note';
  }

  @override
  String pipReasonFailed(String note) {
    return 'Failed: $note';
  }

  @override
  String get pipReasonFailedBare => 'Phase failed';

  @override
  String get pipReasonStopped => 'Pipeline stopped';

  @override
  String get pipReasonAgent => 'Agent is waiting';

  @override
  String get pipReasonPartial => 'Report: partial';

  @override
  String get pipReasonBlocked => 'Report: blocked';

  @override
  String pipPhasesDone(int done, int total) {
    return '$done of $total phases done';
  }

  @override
  String pipDiffStat(int files, int added, int removed) {
    return '$files files, +$added -$removed';
  }

  @override
  String get pipMerge => 'Fill in merge command';

  @override
  String get pipMergeFilled =>
      'Typed on the computer. Press Enter there to merge.';

  @override
  String get pipOpenPane => 'Open pane';

  @override
  String get pipPaneGone => 'That pane is no longer open.';

  @override
  String get pipNeedFull => 'Merge needs Full access.';

  @override
  String get stlTitle => 'Sub-agents over time';

  @override
  String get errRoleDenied => 'This phone\'s role does not allow this action';

  @override
  String get adoptTag => 'Outside Orrery';

  @override
  String get adoptButton => 'Open in Orrery';

  @override
  String get adoptTitleIdle => 'Open in Orrery?';

  @override
  String get adoptTitleBusy => 'Open in Orrery when idle?';

  @override
  String get adoptTitleAsking => 'Answer in the other terminal first';

  @override
  String get adoptTitleGone => 'Open in Orrery?';

  @override
  String get adoptBodyIdle =>
      'Orrery will close the agent in the external terminal and reopen the same session in an Orrery pane. History is kept.';

  @override
  String get adoptBodyBusy =>
      'The agent is working. Orrery waits until it is idle, then closes it in the external terminal and reopens the session in a pane. History is kept.';

  @override
  String get adoptBodyAsking =>
      'The agent is waiting for an answer. Answer in the external terminal first. Orrery does not close it while a question is open.';

  @override
  String get adoptBodyGone =>
      'The agent already exited in the external terminal. Orrery opens the session in a pane directly. History is kept.';

  @override
  String get adoptConfirmIdle => 'Close and open';

  @override
  String get adoptConfirmBusy => 'Wait and open';

  @override
  String get adoptConfirmAsking => 'Wait and open';

  @override
  String get adoptConfirmGone => 'Open';

  @override
  String get adoptStageWaiting => 'Waiting until the agent is idle';

  @override
  String get adoptStageAsking =>
      'Waiting for your answer in the external terminal';

  @override
  String get adoptStageStopping => 'Closing the agent in the external terminal';

  @override
  String get adoptStageOpen => 'Pane opened on the computer';

  @override
  String get adoptStageFailed => 'Could not open in Orrery';

  @override
  String get adoptStageCanceled => 'Canceled';

  @override
  String get adoptWaitingHint =>
      'Nothing is closed until the agent is idle. You can hide this and keep using the app.';

  @override
  String get adoptOpenedHint =>
      'The session now runs in an Orrery pane. Chat, replies and notifications work as usual.';

  @override
  String get adoptCancel => 'Cancel';

  @override
  String get adoptClose => 'Close';

  @override
  String get adoptHide => 'Hide';

  @override
  String get adoptErrInPane => 'This session is already in an Orrery pane';

  @override
  String get adoptErrChanged =>
      'The session is gone or changed. Check the list and try again';

  @override
  String get adoptErrNoResume => 'This session cannot be resumed in Orrery';

  @override
  String get adoptErrSelf =>
      'This agent is running Orrery itself and cannot be closed';

  @override
  String get adoptErrUnavailable =>
      'Open the Orrery window on the computer first';

  @override
  String get adoptErrNewTurn =>
      'A new turn started. Try again when the agent is idle';

  @override
  String get adoptErrTimeout =>
      'The agent stayed busy for 30 minutes. Stopped waiting';

  @override
  String get adoptErrStuck => 'The agent did not exit within 10 seconds';

  @override
  String get adoptErrStopping => 'Already closing, cannot cancel now';
}
