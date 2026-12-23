// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Vietnamese (`vi`).
class AppLocalizationsVi extends AppLocalizations {
  AppLocalizationsVi([String locale = 'vi']) : super(locale);

  @override
  String get appTitle => 'Orrery Remote';

  @override
  String get spikeTooltip => 'Đo terminal';

  @override
  String get pairMachine => 'Ghép máy';

  @override
  String get noMachines => 'Chưa ghép máy nào';

  @override
  String get noMachinesHint =>
      'Mở Settings > Remote trong Orrery trên máy tính rồi quét mã QR.';

  @override
  String forgetTitle(String name) {
    return 'Gỡ $name?';
  }

  @override
  String get forgetBody =>
      'Điện thoại sẽ quên máy này và xoá dữ liệu đã lưu. Có thể ghép lại sau.';

  @override
  String get cancel => 'Huỷ';

  @override
  String get forget => 'Gỡ';

  @override
  String lastSeenAt(String time) {
    return 'Dữ liệu cũ, lúc $time';
  }

  @override
  String panesCount(int count) {
    return '$count pane';
  }

  @override
  String needsYouCount(int count) {
    return '$count cần bạn';
  }

  @override
  String runningCount(int count) {
    return '$count đang chạy';
  }

  @override
  String doneCount(int count) {
    return '$count xong';
  }

  @override
  String subagentsCount(int count) {
    return '$count subagent';
  }

  @override
  String get statusWorking => 'Đang chạy';

  @override
  String get statusSubagents => 'Subagent đang chạy';

  @override
  String get statusAsked => 'Xin quyền';

  @override
  String get statusFailed => 'Lỗi';

  @override
  String get statusDone => 'Xong việc';

  @override
  String get statusStarting => 'Đang khởi động';

  @override
  String get statusEnded => 'Đã kết thúc';

  @override
  String get statusParked => 'Tạm gác';

  @override
  String get statusIdle => 'Rảnh';

  @override
  String get linkIdle => 'Chưa nối';

  @override
  String get linkDiscovering => 'Đang tìm máy';

  @override
  String get linkHandshaking => 'Đang nối';

  @override
  String get linkLan => 'LAN';

  @override
  String get linkRelay => 'Relay';

  @override
  String linkReconnecting(int attempt) {
    return 'Nối lại, lần $attempt';
  }

  @override
  String get linkOffline => 'Offline';

  @override
  String get linkProtoTooOld => 'Cần cập nhật';

  @override
  String get linkRevoked => 'Đã thu hồi';

  @override
  String get reasonDesktopAbsent => 'Máy tính không có mặt trên relay.';

  @override
  String get reasonRemoteOff => 'Remote đang tắt trên máy tính.';

  @override
  String get reasonRestarting => 'Máy tính đang khởi động lại Orrery.';

  @override
  String get reasonTokenExpired =>
      'Quyền relay đã hết hạn. Nối cùng Wi-Fi với máy một lần để gia hạn.';

  @override
  String get reasonRateLimited => 'Thử quá nhiều lần. Đang chờ rồi thử lại.';

  @override
  String get reasonNetworkLost => 'Điện thoại không có mạng.';

  @override
  String get reasonNoRoute => 'Không có đường tới máy tính.';

  @override
  String get reasonHandshakeFailed => 'Bắt tay bảo mật thất bại.';

  @override
  String offlineBanner(String time) {
    return 'Máy offline, dữ liệu lúc $time';
  }

  @override
  String get offlineNoData => 'Máy offline, chưa có dữ liệu lưu';

  @override
  String get retry => 'Thử lại';

  @override
  String get errDenied => 'Máy tính từ chối thao tác này.';

  @override
  String get errBusy => 'Pane đang bận. Thử lại sau giây lát.';

  @override
  String get errLimit => 'Đã chạm limit.';

  @override
  String get errNotFound => 'Không tìm thấy, có thể đã đóng.';

  @override
  String get errInvalid => 'Yêu cầu không hợp lệ.';

  @override
  String get errTimeout => 'Máy tính không trả lời kịp.';

  @override
  String get errOffline => 'Máy đang offline.';

  @override
  String get errRate => 'Gửi lệnh quá nhanh. Chậm lại.';

  @override
  String get errNeedsAuth =>
      'Lệnh này cần xác thực thiết bị. Cập nhật app để gửi.';

  @override
  String get errProto => 'Phiên bản app và desktop không khớp.';

  @override
  String get errInternal => 'Máy tính gặp lỗi.';

  @override
  String get revokedTitle => 'Máy đã thu hồi điện thoại này';

  @override
  String get revokedBody =>
      'Dữ liệu đã lưu đã bị xoá. Ghép lại từ Settings > Remote trên máy tính.';

  @override
  String get removeMachine => 'Gỡ máy';

  @override
  String get protoTitle => 'Cập nhật app hoặc desktop';

  @override
  String get protoBody =>
      'App này và Orrery trên máy tính dùng phiên bản giao thức khác nhau.';

  @override
  String get back => 'Quay lại';

  @override
  String confirmMore(int count) {
    return 'Còn $count yêu cầu đang chờ';
  }

  @override
  String confirmExpires(int seconds) {
    return 'Tự huỷ sau $seconds giây';
  }

  @override
  String get missionControl => 'Mission Control';

  @override
  String get inbox => 'Inbox';

  @override
  String get more => 'Thêm';

  @override
  String reopenPane(int count) {
    return 'Mở lại pane vừa đóng ($count)';
  }

  @override
  String get openPane => 'Mở pane';

  @override
  String get workspaceLoading => 'Đang tải Workspace';

  @override
  String get workspaceEmpty => 'Workspace đang trống';

  @override
  String get workspaceEmptyHint => 'Mở một pane để làm việc từ điện thoại.';

  @override
  String get otherProject => 'Không thuộc project';

  @override
  String get inboxEmpty => 'Không có gì cần bạn';

  @override
  String get inboxEmptyHint => 'Xin quyền và việc đã xong sẽ hiện ở đây.';

  @override
  String get inboxWaiting => 'đang chờ bạn';

  @override
  String get inboxDone => 'đã xong';

  @override
  String get inboxGroupMenu => 'Chờ trả lời menu';

  @override
  String get inboxGroupPermission => 'Xin quyền';

  @override
  String get inboxGroupQuestion => 'Câu hỏi';

  @override
  String get inboxGroupClash => 'Đụng file';

  @override
  String get inboxGroupError => 'Lỗi';

  @override
  String get inboxGroupNote => 'Ghi chú của agent';

  @override
  String get inboxGroupDone => 'Xong, chưa xem';

  @override
  String get inboxReasonMenu => 'Đang chờ chọn trong menu';

  @override
  String get inboxReasonPermission => 'Xin quyền';

  @override
  String get inboxReasonQuestion => 'Chờ chủ nhân trả lời';

  @override
  String inboxReasonClash(String file, String peer) {
    return 'Cùng sửa $file với $peer';
  }

  @override
  String get inboxReasonFailed => 'Lỗi';

  @override
  String get inboxReasonLoop => 'Lỗi lặp lại liên tục';

  @override
  String get inboxReasonChecks => 'Checks lỗi trong thư mục của nó';

  @override
  String get inboxReasonStuck => 'Im lặng khi đang chạy';

  @override
  String get inboxReasonNote => 'Có ghi chú cho chủ nhân';

  @override
  String get inboxReasonDone => 'Xong, chưa xem';

  @override
  String get filterAll => 'Tất cả';

  @override
  String get filterNeeds => 'Cần bạn';

  @override
  String get filterRunning => 'Đang chạy';

  @override
  String get filterDone => 'Xong';

  @override
  String get filterIdle => 'Rảnh';

  @override
  String get missionEmpty => 'Không có pane nào khớp bộ lọc';

  @override
  String get tabClosed => 'Tab này đã đóng trên máy tính';

  @override
  String get linkUnknownMachine => 'Chưa ghép máy này';

  @override
  String get linkPaneGone => 'Pane này không còn mở';

  @override
  String get paneClosed => 'Pane đang xem đã đóng';

  @override
  String get tabActions => 'Thao tác tab';

  @override
  String get renameTab => 'Đổi tên tab';

  @override
  String get renameSession => 'Đổi tên session';

  @override
  String get renameSessionHint => 'Để trống = tên gốc';

  @override
  String get renameMachine => 'Đổi tên máy tính';

  @override
  String get renameMachineHint => 'Để trống = tên do máy tính đặt';

  @override
  String machineOriginal(String name) {
    return 'Máy tính đặt tên $name';
  }

  @override
  String get renameHint => 'Để trống = tên mặc định';

  @override
  String get save => 'Lưu';

  @override
  String get movePane => 'Chuyển pane sang tab khác';

  @override
  String get compact => 'Compact';

  @override
  String get compactTitle => 'Compact agent này?';

  @override
  String get compactBody =>
      'Orrery sẽ gửi prompt bàn giao và /compact vào pane này.';

  @override
  String get closePane => 'Đóng pane';

  @override
  String closePaneTitle(String title) {
    return 'Đóng $title?';
  }

  @override
  String get closePaneBody =>
      'Pane cũng đóng trên máy tính. Có thể mở lại từ menu.';

  @override
  String get tapToView => 'Chạm để xem';

  @override
  String get typerYou => 'Bạn đang gõ';

  @override
  String get typerViewOnly => 'Chỉ xem';

  @override
  String get typeDirect => 'Gõ thẳng vào terminal';

  @override
  String get inputHint => 'Tin nhắn hoặc lệnh';

  @override
  String get inputOffline => 'Offline, không gõ được';

  @override
  String get send => 'Gửi';

  @override
  String get answerYes => 'Có';

  @override
  String get answerYesAlways => 'Có luôn';

  @override
  String get answerNo => 'Không';

  @override
  String get answerEsc => 'Esc';

  @override
  String get paneNotTerminal =>
      'Pane này không phải terminal. Mở trên máy tính.';

  @override
  String get attachLimit =>
      'Chỉ xem được 4 terminal cùng lúc. Đóng bớt một cái.';

  @override
  String sessionEnded(int code) {
    return 'Phiên đã kết thúc (code $code)';
  }

  @override
  String get sessionLost => 'Mất terminal trên máy tính';

  @override
  String get pickProject => 'Project';

  @override
  String get noProjects =>
      'Chưa có project. Thêm favorites trên máy tính trước.';

  @override
  String get pickAgent => 'Mở bằng';

  @override
  String get shell => 'Shell';

  @override
  String get promptOptional => 'Prompt (tuỳ chọn)';

  @override
  String get promptHint => 'Agent làm gì đầu tiên?';

  @override
  String get submitNow => 'Gửi luôn';

  @override
  String get submitNowHint => 'Tắt: prompt chỉ được gõ sẵn, bạn tự Enter sau.';

  @override
  String get openPaneAction => 'Mở';

  @override
  String get paneOpened => 'Đã mở pane';

  @override
  String get pairBadQr => 'Mã QR không đúng';

  @override
  String get pairExpired => 'Mã QR đã hết hạn, tạo mã mới trên máy tính.';

  @override
  String get pairNoRoute => 'Không thấy máy trong mạng LAN.';

  @override
  String get pairNetwork => 'Mất kết nối khi ghép, quét lại mã.';

  @override
  String get pairKeyMismatch => 'Khoá máy không khớp mã QR, dừng ghép.';

  @override
  String get pairTimeout => 'Máy không trả lời kịp.';

  @override
  String get pairDenied => 'Máy tính từ chối.';

  @override
  String get pairProtocol => 'Lỗi giao thức khi ghép.';

  @override
  String get pairing => 'Đang ghép...';

  @override
  String get pairViaLan => 'Đang ghép qua Wi-Fi (LAN)...';

  @override
  String get pairViaRelay => 'Khác mạng, đang ghép qua relay...';

  @override
  String get pushTitle => 'Thông báo';

  @override
  String get pushHint => 'Báo khi có pane cần bạn lúc app đang đóng.';

  @override
  String get pushNotSetUp =>
      'Chưa thiết lập trên máy tính. Thêm dự án Firebase trong Settings > Remote của Orrery.';

  @override
  String get pushForeign => 'Máy này dùng Firebase khác, không nhận thông báo';

  @override
  String get pushRevoked => 'Quyền thông báo đang tắt trong cài đặt hệ thống.';

  @override
  String get pushDenied =>
      'Quyền thông báo bị từ chối. Cho phép trong cài đặt hệ thống.';

  @override
  String get pushUnavailable => 'Bản này chưa dùng được thông báo.';

  @override
  String get pushContent => 'Kèm nội dung';

  @override
  String get pushContentHint =>
      'Hiện agent, phiên, project và câu hỏi trong thông báo. Tắt: chỉ chữ cố định.';

  @override
  String get pushFixedDoneTitle => 'Agent đã xong lượt';

  @override
  String get pushFixedDoneBody => 'Một phiên vừa xong lượt. Chạm để mở.';

  @override
  String get pushFixedQuestionTitle => 'Agent đang hỏi';

  @override
  String get pushFixedQuestionBody =>
      'Một phiên đang chờ câu trả lời. Chạm để mở.';

  @override
  String get pushFixedPermissionTitle => 'Cần cấp quyền';

  @override
  String get pushFixedPermissionBody =>
      'Một phiên đang chờ bạn cho phép. Chạm để mở.';

  @override
  String get pushFixedErrorTitle => 'Phiên bị lỗi';

  @override
  String get pushFixedErrorBody => 'Một phiên vừa dừng vì lỗi. Chạm để mở.';

  @override
  String get pushFixedSecurityTitle => 'Cảnh báo bảo mật Orrery';

  @override
  String get pushFixedSecurityBody =>
      'Có thiết bị mới, IP bị chặn hoặc nơi nối lạ trên máy tính. Xem Cài đặt > Điều khiển từ xa trên máy tính.';

  @override
  String get pushFixedAttentionTitle => 'Phiên cần chú ý';

  @override
  String get pushFixedAttentionBody => 'Một phiên cần bạn. Chạm để mở.';

  @override
  String get pushFixedRunningTitle => 'Agent đang chạy';

  @override
  String get pushFixedRunningBody => 'Một phiên đã chạy khá lâu. Chạm để mở.';

  @override
  String get pushFixedOpenTitle => 'Mở từ máy tính';

  @override
  String get pushFixedOpenBody => 'Chạm để mở pane này.';

  @override
  String get pushRunningChannel => 'Phiên đang chạy';

  @override
  String get pushActionOpen => 'Mở';

  @override
  String get pushActionStop => 'Dừng (Esc)';

  @override
  String get pushStoppedTitle => 'Đã dừng';

  @override
  String get pushStoppedBody => 'Đã gửi Esc vào pane.';

  @override
  String get stopConfirmTitle => 'Dừng agent này?';

  @override
  String stopConfirmBody(String pane) {
    return 'Gửi Esc vào $pane. Việc đang chạy sẽ bị ngắt.';
  }

  @override
  String get stopConfirmAction => 'Dừng';

  @override
  String get stopOffline => 'Chưa nối được máy tính, chưa gửi Esc';

  @override
  String get stopNotRunning => 'Agent không còn chạy, chưa gửi gì';

  @override
  String get pushMenuStale => 'Câu hỏi đã đổi, mở pane để xem';

  @override
  String get pushFixedTestTitle => 'Orrery';

  @override
  String get pushFixedTestBody =>
      'Thông báo thử từ máy tính. Push đã hoạt động.';

  @override
  String get pairScanHint => 'Quét mã QR trong Settings của Orrery';

  @override
  String get navWorkspace => 'Workspace';

  @override
  String get vMonitor => 'Quỹ đạo';

  @override
  String get vMonitorEmpty => 'Máy tính chưa có session nào.';

  @override
  String get monLimitTitle => 'Dữ liệu quá lớn để gửi';

  @override
  String monLimitBody(String size, String max) {
    return 'Máy tính có $size dữ liệu giám sát, vượt giới hạn $max mỗi tin. Đóng bớt session cũ trên máy tính rồi Thử lại.';
  }

  @override
  String get monTrimmed => 'Đã lược bớt dữ liệu cũ để vừa giới hạn';

  @override
  String vTokens(String count) {
    return '$count token';
  }

  @override
  String vContextPct(int percent) {
    return 'context $percent%';
  }

  @override
  String get vNotInWorkspace => 'Session này chưa mở trong Workspace.';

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
  String get vRetry => 'Thử lại';

  @override
  String get vErrNotRepo => 'Thư mục này không phải git repo.';

  @override
  String get vErrConflict => 'File đã đổi trên máy tính.';

  @override
  String get vErrMissing => 'File không còn tồn tại.';

  @override
  String get vErrTooLarge => 'Quá lớn để xử lý trên điện thoại.';

  @override
  String get vErrExists => 'Tên này đã tồn tại.';

  @override
  String get vErrNotMerged => 'Branch chưa được merge.';

  @override
  String get vErrCurrent => 'Đây là branch hiện tại.';

  @override
  String get vErrNoUpstream => 'Branch chưa có upstream.';

  @override
  String get vErrNonFf => 'Không fast-forward được. Xử lý trên máy tính.';

  @override
  String get vErrAuth => 'Remote từ chối thông tin đăng nhập.';

  @override
  String get vErrNothing => 'Không có gì để commit.';

  @override
  String get vErrEmptyMessage => 'Nhập commit message trước.';

  @override
  String get vErrPushed => 'Commit này đã được push.';

  @override
  String get vErrHook => 'Git hook từ chối commit.';

  @override
  String get vErrFailed => 'Lệnh thất bại.';

  @override
  String get vCancelled => 'Đã huỷ.';

  @override
  String get vChecklist => 'Checklist trước khi merge';

  @override
  String get vClEmpty => 'Chưa có mục nào. Agent và máy tính sẽ thêm vào.';

  @override
  String get vClReady => 'Sẵn sàng merge';

  @override
  String vClOpen(int count) {
    return '$count chưa xong';
  }

  @override
  String get vClByAgent => 'Do agent thêm';

  @override
  String get vClCheck => 'Kiểm';

  @override
  String get vClNone => 'Chưa chọn script kiểm';

  @override
  String get vClIdle => 'Chưa chạy';

  @override
  String get vClRunning => 'Đang chạy';

  @override
  String get vClPass => 'Đạt';

  @override
  String get vClFail => 'Lỗi';

  @override
  String get vClStale => 'Đã cũ, có commit mới sau lần chạy';

  @override
  String get vClRun => 'Chạy kiểm';

  @override
  String get vClRunStarted => 'Đã bắt đầu chạy kiểm trên máy tính';

  @override
  String get vErrCheckRunning => 'Máy tính đang chạy kiểm rồi.';

  @override
  String get vErrNoScript => 'Hãy chọn script kiểm trên máy tính trước.';

  @override
  String get vErrNoIntegration =>
      'Hãy bật shell integration trên máy tính trước.';

  @override
  String get vErrCheckOff => 'Thư mục này chưa dùng được checklist.';

  @override
  String get vWaitConfirm => 'Xác nhận trên điện thoại để tiếp tục.';

  @override
  String get vFindFile => 'Tìm file';

  @override
  String get vFindFileHint => 'Gõ một phần tên hoặc đường dẫn file.';

  @override
  String get vFindInFile => 'Tìm trong file';

  @override
  String get vNoMatches => 'Không có kết quả';

  @override
  String get vPrevMatch => 'Kết quả trước';

  @override
  String get vNextMatch => 'Kết quả sau';

  @override
  String get vListTruncated => 'Danh sách bị cắt ở giới hạn của máy tính.';

  @override
  String get vFolderEmpty => 'Thư mục trống.';

  @override
  String get vEdit => 'Sửa';

  @override
  String get vSaved => 'Đã lưu';

  @override
  String get vDiscardEditsTitle => 'Bỏ phần đã sửa?';

  @override
  String get vDiscardEditsBody => 'Phần bạn đã gõ chưa được lưu.';

  @override
  String get vKeepEditing => 'Sửa tiếp';

  @override
  String get vDiscard => 'Bỏ';

  @override
  String get vFileTooBigPhone => 'File quá lớn cho điện thoại.';

  @override
  String get vFileBinary => 'File nhị phân, không hiện được.';

  @override
  String get vFileImage => 'File ảnh, mở trên máy tính.';

  @override
  String vFileTooLarge(String size) {
    return 'File $size, quá lớn để mở ở đây.';
  }

  @override
  String get vFileNotUtf8 =>
      'File không phải text UTF-8, chỉ mở trên máy tính.';

  @override
  String get vFileChangedOnDisk =>
      'File đã đổi trên máy tính. Phần sửa của bạn chưa được lưu.';

  @override
  String get vCopied => 'Đã chép';

  @override
  String get vCopyMine => 'Chép bản của tôi';

  @override
  String get vReloadDiscard => 'Tải lại, bỏ phần sửa';

  @override
  String get vDiffBinary => 'File nhị phân, không có diff text.';

  @override
  String get vDiffTooLarge => 'Diff quá lớn để hiện.';

  @override
  String get vDiffEmpty => 'Không có khác biệt.';

  @override
  String vUnchangedLines(int count) {
    return '$count dòng không đổi';
  }

  @override
  String get vChangesClean => 'Không có thay đổi nào.';

  @override
  String vStaged(int count) {
    return 'Đã stage ($count)';
  }

  @override
  String vUnstaged(int count) {
    return 'Thay đổi ($count)';
  }

  @override
  String get vStageAll => 'Stage hết';

  @override
  String get vUnstageAll => 'Unstage hết';

  @override
  String get vStage => 'Stage';

  @override
  String get vUnstage => 'Unstage';

  @override
  String get vDiscardChanges => 'Bỏ thay đổi';

  @override
  String get vDetachedHead => 'Detached HEAD';

  @override
  String get vCommitMessage => 'Commit message';

  @override
  String get vCommit => 'Commit';

  @override
  String get vCommitted => 'Đã commit';

  @override
  String get vNoCommits => 'Chưa có commit nào.';

  @override
  String get vBranches => 'Branches';

  @override
  String get vCommitDetail => 'Commit';

  @override
  String vFilesChanged(int count) {
    return '$count file đổi';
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
  String get vFetched => 'Đã fetch';

  @override
  String get vNewBranch => 'Branch mới';

  @override
  String get vBranchName => 'Tên branch';

  @override
  String vBranchFrom(String base) {
    return 'Tạo từ $base';
  }

  @override
  String get vCreate => 'Tạo';

  @override
  String vBranchCreated(String name) {
    return 'Đã tạo $name';
  }

  @override
  String get vUpdateBranch => 'Cập nhật (fast-forward)';

  @override
  String get vUpdated => 'Đã cập nhật';

  @override
  String get vDeleteBranch => 'Xoá';

  @override
  String get vUpstreamGone => 'upstream đã mất';

  @override
  String get vPushAction => 'Push...';

  @override
  String vPushTitle(String branch) {
    return 'Push $branch';
  }

  @override
  String vPushTarget(String target) {
    return 'Tới $target';
  }

  @override
  String vPushOutgoing(int count) {
    return '$count commit sẽ gửi';
  }

  @override
  String get vPushNewBranch => 'Tạo branch mới trên remote.';

  @override
  String get vAndMore => 'và nữa...';

  @override
  String get vPushed => 'Đã push';

  @override
  String get vRunNoConfigs =>
      'Project chưa có run configuration. Tạo trên máy tính.';

  @override
  String get vRunConfig => 'Configuration';

  @override
  String get vRunDevice => 'Thiết bị';

  @override
  String get vRunStart => 'Chạy';

  @override
  String get vRunHotReload => 'Hot reload';

  @override
  String get vRunRestart => 'Chạy lại';

  @override
  String get vRunStop => 'Dừng';

  @override
  String get vRunNoLog => 'Chưa có log';

  @override
  String get pushFixedApkTitle => 'APK sẵn sàng để cài';

  @override
  String get pushFixedApkBody => 'Chạm để tải về, cần cùng Wi-Fi.';

  @override
  String get pushActionInstall => 'Tải và cài';

  @override
  String get apkTitle => 'Cài bản build';

  @override
  String get apkReady => 'Tải bản build này qua cùng Wi-Fi rồi mở trình cài.';

  @override
  String get apkStart => 'Tải và cài';

  @override
  String get apkDownloading => 'Đang tải';

  @override
  String apkDownloadingPercent(int percent) {
    return 'Đang tải $percent%';
  }

  @override
  String get apkVerifying => 'Đang kiểm SHA-256';

  @override
  String get apkInstalling => 'Đang mở trình cài';

  @override
  String get apkStarted => 'Đã mở trình cài. Xác nhận ở đó để hoàn tất.';

  @override
  String get apkNeedPermission =>
      'Cho phép Orrery Remote cài app không rõ nguồn, rồi quay lại đây.';

  @override
  String get apkOpenSettings => 'Mở cài đặt';

  @override
  String get apkRetry => 'Thử lại';

  @override
  String get apkCancel => 'Huỷ';

  @override
  String get apkClose => 'Đóng';

  @override
  String get apkErrExpired =>
      'Liên kết đã hết hạn. Gửi lại bản build từ máy tính.';

  @override
  String get apkErrLan => 'Cần cùng Wi-Fi với máy tính để tải.';

  @override
  String get apkErrInterrupted => 'Tải bị đứt giữa chừng. Thử lại.';

  @override
  String get apkErrSpace => 'Điện thoại không đủ dung lượng trống.';

  @override
  String get apkErrSize =>
      'Dung lượng file không khớp với bản gửi. Đã dừng tải.';

  @override
  String get apkErrSha =>
      'File không qua kiểm SHA-256. Đã xoá file, không cài.';

  @override
  String get apkErrInstall => 'Không mở được trình cài.';

  @override
  String get apkErrInvalid => 'Bản gửi không hợp lệ.';

  @override
  String get runLogTitle => 'Log';

  @override
  String get runLogOpen => 'Xem log đầy đủ';

  @override
  String get runLogEmpty => 'Chưa có dòng log';

  @override
  String get runLogUnsupported =>
      'Máy tính này chưa hỗ trợ Run log. Cập nhật Orrery trên máy tính.';

  @override
  String get runLogGap => 'Các dòng cũ hơn đã bị bỏ';

  @override
  String get runLogAll => 'Tất cả';

  @override
  String get runLogSendCrash => 'Gửi crash cho agent';

  @override
  String get runLogNoAgent => 'Chưa mở pane agent nào cho project này';

  @override
  String get runLogPickAgent => 'Gửi crash cho agent nào?';

  @override
  String get runLogCrashPrompt =>
      'App bị crash khi đang chạy. Hãy đọc log crash này và sửa nguyên nhân:';

  @override
  String get runLogCrashFilled => 'Đã điền crash vào ô nhập. Chưa gửi gì cả.';

  @override
  String get lockReason => 'Mở khoá Orrery Remote';

  @override
  String get lockTitle => 'Orrery Remote đang khoá';

  @override
  String get lockBody =>
      'Xác thực bằng vân tay, khuôn mặt hoặc khoá màn hình của máy để tiếp tục.';

  @override
  String get lockUnlock => 'Mở khoá';

  @override
  String get lockCancelled => 'Đã huỷ xác thực.';

  @override
  String get lockFailed => 'Xác thực lỗi, thử lại.';

  @override
  String get lockNoCredentials =>
      'Máy chưa đặt khoá màn hình. Đặt PIN, mẫu hình, mật khẩu hoặc vân tay trong cài đặt hệ thống.';

  @override
  String get lockOpenSecurity => 'Mở cài đặt bảo mật';

  @override
  String get lockTurnOff => 'Tắt khoá app';

  @override
  String get lockTurnOffTitle => 'Tắt khoá app?';

  @override
  String get lockTurnOffWarn =>
      'Bất kỳ ai cầm điện thoại này sẽ mở được session và terminal của bạn.';

  @override
  String get lockSettingsTitle => 'Khoá app';

  @override
  String get lockSwitch => 'Yêu cầu xác thực';

  @override
  String get lockSwitchHint => 'Vân tay, khuôn mặt hoặc khoá màn hình của máy.';

  @override
  String get lockAfter => 'Hỏi lại sau';

  @override
  String get lockEveryOpen => 'Mỗi lần mở app';

  @override
  String get lockMinutes15 => '15 phút';

  @override
  String get lockHour1 => '1 giờ (mặc định)';

  @override
  String get lockHours4 => '4 giờ';

  @override
  String get lockSaveFailed => 'Không lưu được cài đặt.';

  @override
  String get homeTitle => 'Máy của tôi';

  @override
  String get homeConnected => 'Đang kết nối';

  @override
  String get homeDuplicates => 'Bản trùng tên';

  @override
  String idleCount(int count) {
    return '$count rảnh';
  }

  @override
  String pairedOn(String date) {
    return 'Ghép $date';
  }

  @override
  String cleanOld(int count) {
    return 'Dọn $count bản cũ';
  }

  @override
  String get cleanOldTitle => 'Dọn bản cũ?';

  @override
  String cleanOldBody(int count) {
    return 'Điện thoại sẽ quên $count bản trùng tên với bản mới hơn. Bản mới giữ nguyên.';
  }

  @override
  String get cleanOldDone => 'Đã dọn bản cũ.';

  @override
  String get pairNewMachine => 'Ghép máy mới';

  @override
  String get enterCodeManual => 'Nhập mã thủ công';

  @override
  String get pairTabScan => 'Quét QR';

  @override
  String get pairTabCode => 'Nhập mã';

  @override
  String get pairScanTitle => 'Đưa mã QR vào khung';

  @override
  String get pairE2eTitle => 'Kết nối mã hoá đầu cuối';

  @override
  String get pairE2eBody =>
      'Điện thoại và máy dùng chung khoá Noise. Relay chỉ chuyển byte đã mã hoá.';

  @override
  String get pairCodeLabel => 'Mã ghép trên máy tính';

  @override
  String get pairCodeField => 'Mã ghép';

  @override
  String get pairCodeSubmit => 'Ghép';

  @override
  String get chipWaiting => 'Chờ bạn';

  @override
  String monFilterAll(int count) {
    return 'Tất cả $count';
  }

  @override
  String monFilterRunning(int count) {
    return 'Đang chạy $count';
  }

  @override
  String monFilterWaiting(int count) {
    return 'Chờ bạn $count';
  }

  @override
  String monFilterIdle(int count) {
    return 'Rảnh $count';
  }

  @override
  String get monFilterEmpty => 'Không có session nào trong bộ lọc này';

  @override
  String get viewModeToCompact => 'Nhóm theo trạng thái';

  @override
  String get viewModeToCards => 'Xem dạng thẻ';

  @override
  String get viewModeToGrid => 'Xem lưới mọi pane';

  @override
  String get viewModeToSingle => 'Xem từng pane';

  @override
  String get detailSubagents => 'Sub-agent';

  @override
  String detailStarted(String time) {
    return 'Từ $time';
  }

  @override
  String get detailOpenTerminal => 'Mở terminal';

  @override
  String get detailNotInWorkspace => 'Session này chưa mở trong Workspace';

  @override
  String get detailTool => 'Tool đang chạy';

  @override
  String get detailWaiting => 'Đang chờ';

  @override
  String get detailContext => 'Ngữ cảnh';

  @override
  String get detailNoSubagents => 'Chưa có sub-agent';

  @override
  String get wsTitle => 'Workspace';

  @override
  String get wsOpenFull => 'Mở toàn màn hình';

  @override
  String wsPaneHint(int count) {
    return 'Vuốt ngang để đổi pane, $count pane trong tab';
  }

  @override
  String get wsNoTabs => 'Chưa có tab nào';

  @override
  String get wsAllTabs => 'Tất cả';

  @override
  String paneSheetTitle(String tab) {
    return 'Pane trong tab $tab';
  }

  @override
  String get paneSheetOpen => 'Đổi pane';

  @override
  String diffAdded(int count) {
    return '$count thêm';
  }

  @override
  String diffRemoved(int count) {
    return '$count xoá';
  }

  @override
  String fileLines(int count) {
    return '$count dòng';
  }

  @override
  String get fileReadOnly => 'chỉ đọc';

  @override
  String get fileEditing => 'đang sửa';

  @override
  String get fileUnsaved => 'Chưa lưu';

  @override
  String get navSettings => 'Cài đặt';

  @override
  String get settingsTitle => 'Cài đặt';

  @override
  String get settingsSecurity => 'Bảo mật';

  @override
  String get settingsAppearance => 'Giao diện';

  @override
  String get settingsLanguage => 'Ngôn ngữ';

  @override
  String get settingsTheme => 'Chủ đề';

  @override
  String get settingsFollowsMachine => 'Theo máy tính';

  @override
  String get switchMachineTitle => 'Đổi máy';

  @override
  String get switchMachineTooltip => 'Đổi máy';

  @override
  String get switchMachineCurrent => 'Đang xem';

  @override
  String get settingsFollowDesktop => 'Theo desktop';

  @override
  String get settingsFollowDesktopHint =>
      'Dùng theme và ngôn ngữ của máy tính đang xem. Tắt thì giữ theo điện thoại.';

  @override
  String get settingsFollowsPhone => 'Theo điện thoại';

  @override
  String allWaitingStrip(int count) {
    return '$count việc chờ bạn';
  }

  @override
  String get allInboxTitle => 'Việc chờ bạn';

  @override
  String get allInboxStale => 'Dữ liệu cũ, mở pane để cập nhật';

  @override
  String get allInboxOpenPane => 'Mở pane';

  @override
  String get allInboxMore => 'Xem thêm';

  @override
  String get allInboxLess => 'Thu gọn';

  @override
  String get settingsAbout => 'Về app';

  @override
  String get settingsAppName => 'Orrery Remote';

  @override
  String get settingsAppHint => 'Điều khiển từ xa app Orrery trên máy tính';

  @override
  String get settingsMachine => 'Máy đang kết nối';

  @override
  String get lockShortEvery => 'Mỗi lần';

  @override
  String get lockShortMinutes15 => '15 phút';

  @override
  String get lockShortHour1 => '1 giờ';

  @override
  String get lockShortHours4 => '4 giờ';

  @override
  String get settingsPushHint =>
      'Chọn loại thông báo gửi về điện thoại này. Máy tính gửi cả khi app đang đóng.';

  @override
  String get actTitle => 'Hoạt động gần đây';

  @override
  String get actEmpty => 'Chưa có hoạt động';

  @override
  String get actStarted => 'Session bắt đầu';

  @override
  String get actEnded => 'Session kết thúc';

  @override
  String get actRenamed => 'Đổi tên';

  @override
  String get actStatus => 'Đổi trạng thái';

  @override
  String get actCleared => 'Đã xoá context';

  @override
  String get actCompacted => 'Đã compact';

  @override
  String get actAgentStarted => 'Sub-agent bắt đầu';

  @override
  String get actAgentDone => 'Sub-agent xong';

  @override
  String get actAgentFailed => 'Sub-agent lỗi';

  @override
  String get actAgentCancelled => 'Sub-agent bị huỷ';

  @override
  String get actTool => 'Tool';

  @override
  String get actToolFailed => 'Tool lỗi';

  @override
  String get actTurnStarted => 'Bắt đầu lượt';

  @override
  String get actTurnDone => 'Xong lượt';

  @override
  String get actTurnFailed => 'Lượt bị lỗi';

  @override
  String get actTurnStopped => 'Lượt bị ngắt';

  @override
  String get actSensitive => 'Thao tác nhạy cảm';

  @override
  String get pushGroupWaiting => 'Session chờ bạn';

  @override
  String get pushGroupDone => 'Session xong';

  @override
  String get pushGroupError => 'Lỗi hoặc thoát bất thường';

  @override
  String get pushPauseTitle => 'Tạm dừng thông báo 1 giờ?';

  @override
  String get pushPauseBody =>
      'Bạn sẽ không nhận thông báo từ máy tính trong 1 giờ tới.';

  @override
  String get pushPauseAction => 'Tạm dừng';

  @override
  String get pushPauseCancel => 'Hủy';

  @override
  String pushPausedTitle(String time) {
    return 'Đang tạm dừng thông báo đến $time';
  }

  @override
  String get pushResumeBody => 'Bật lại thông báo ngay bây giờ?';

  @override
  String get pushResumeAction => 'Bật lại';

  @override
  String get settingsThemeSystem => 'Theo điện thoại';

  @override
  String get settingsThemeLight => 'Sáng';

  @override
  String get settingsThemeDark => 'Tối';

  @override
  String get durationLessThanMinute => '<1p';

  @override
  String durationSeconds(int n) {
    return '${n}s';
  }

  @override
  String durationMinutes(int n) {
    return '${n}p';
  }

  @override
  String durationHours(int n) {
    return '${n}g';
  }

  @override
  String durationDays(int n) {
    return '${n}n';
  }

  @override
  String get chatInbox => 'Hộp thư';

  @override
  String chatWaitingGroup(int n) {
    return 'Chờ bạn, $n';
  }

  @override
  String get chatRecentGroup => 'Gần đây';

  @override
  String get chatNoSessions => 'Chưa có session nào.';

  @override
  String get chatNoMatch => 'Không có session nào khớp.';

  @override
  String get chatSearch => 'Tìm';

  @override
  String get chatSearchHint => 'Tìm session';

  @override
  String get chatMoreTitle => 'Thêm';

  @override
  String get chatNewSession => 'Session mới';

  @override
  String get chatNewShell => 'Shell mới';

  @override
  String get chatNewAdvanced => 'Tuỳ chọn khác';

  @override
  String get chatWhere => 'Ở';

  @override
  String get chatTools => 'File, git, run';

  @override
  String get chatPaneActions => 'Pane';

  @override
  String get chatSession => 'Session';

  @override
  String get chatPlus => 'Thêm';

  @override
  String get chatViewTerminal => 'Xem terminal';

  @override
  String get chatViewChat => 'Xem chat';

  @override
  String get chatOpenTerminal => 'mở terminal';

  @override
  String get chatGone => 'Session này đã đóng.';

  @override
  String get chatHello => 'Chào chủ nhân';

  @override
  String chatAgentAt(String agent, String project) {
    return '$agent ở $project';
  }

  @override
  String chatMessage(String agent) {
    return 'Nhắn $agent';
  }

  @override
  String chatReplyTo(String agent) {
    return 'Trả lời $agent';
  }

  @override
  String get chatChipSummary => 'Tóm tắt project';

  @override
  String get chatChipTest => 'Chạy test';

  @override
  String get chatChipGit => 'Xem git status';

  @override
  String get chatChipTypecheck => 'Sửa lỗi typecheck';

  @override
  String get chatSend => 'Gửi';

  @override
  String get chatStop => 'Dừng';

  @override
  String get chatStopped => 'Đã gửi Esc';

  @override
  String get chatUnsent => 'Chưa gửi';

  @override
  String get chatResend => 'Gửi lại';

  @override
  String get chatOlder => 'Tải cũ hơn';

  @override
  String get chatWorking => 'Đang làm';

  @override
  String get chatCopy => 'Chép';

  @override
  String get chatCopied => 'Đã chép';

  @override
  String get chatCutMore => 'Xem đầy đủ trong terminal';

  @override
  String chatMore(int n) {
    return 'Thêm $n';
  }

  @override
  String chatMoreFiles(int n) {
    return 'Thêm $n file';
  }

  @override
  String chatFilesEdited(int n) {
    return 'Đã sửa $n file';
  }

  @override
  String get chatVerbEdit => 'Sửa';

  @override
  String get chatVerbRun => 'Chạy';

  @override
  String get chatVerbRead => 'Đọc';

  @override
  String get chatVerbSearch => 'Tìm';

  @override
  String get chatVerbWeb => 'Web';

  @override
  String get chatVerbAgent => 'Agent';

  @override
  String get chatLiveEdit => 'Đang sửa';

  @override
  String get chatLiveRun => 'Đang chạy';

  @override
  String get chatLiveRead => 'Đang đọc';

  @override
  String get chatLiveSearch => 'Đang tìm';

  @override
  String get chatLiveWeb => 'Đang tra web';

  @override
  String get chatLiveAgent => 'Đang chạy agent';

  @override
  String chatSumEdit(int n) {
    return 'đã sửa $n lần';
  }

  @override
  String chatSumRun(int n) {
    return 'chạy $n lệnh';
  }

  @override
  String chatSumRead(int n) {
    return 'đọc $n file';
  }

  @override
  String chatSumSearch(int n) {
    return 'tìm $n lần';
  }

  @override
  String chatSumWeb(int n) {
    return 'tra web $n lần';
  }

  @override
  String chatSumAgent(int n) {
    return '$n agent';
  }

  @override
  String chatSumOther(int n) {
    return '$n tool khác';
  }

  @override
  String get chatSumNone => 'Tool';

  @override
  String get chatSysStop => 'Đã dừng';

  @override
  String get chatSysError => 'Lỗi API';

  @override
  String get chatSysLimit => 'Chạm limit';

  @override
  String get chatSysCompact => 'Đã compact';

  @override
  String get chatAskPermission => 'Cho chạy lệnh này?';

  @override
  String get chatAskChoose => 'Chọn một';

  @override
  String chatPicked(String label) {
    return 'Đã chọn $label';
  }

  @override
  String chatSent(String label) {
    return 'Đã gửi $label';
  }

  @override
  String get chatUndo => 'Hoàn tác';

  @override
  String get chatReconnecting => 'Đang nối lại';

  @override
  String chatReconnectingQueued(int n) {
    return 'Đang nối lại, $n byte chưa gửi';
  }

  @override
  String get chatRejoined => 'Đã nối lại';

  @override
  String get chatOffline => 'Mất kết nối';

  @override
  String chatQueued(int n) {
    return 'Chưa gửi: $n byte';
  }

  @override
  String termUnsent(int n) {
    return 'Chưa gửi $n ký tự';
  }

  @override
  String get termSendUnsent => 'Gửi';

  @override
  String get termDropUnsent => 'Bỏ';

  @override
  String chatSlow(int n) {
    return 'Chậm $n ms';
  }

  @override
  String get chatNoNet => 'Mất mạng';

  @override
  String chatContext(int n) {
    return 'Context $n%';
  }

  @override
  String pairConfirmTitle(String name) {
    return 'Ghép đôi với $name?';
  }

  @override
  String get pairConfirmSourceUsb => 'Qua cáp USB';

  @override
  String get pairConfirmSourceDevice => 'Qua cáp USB hoặc app trên máy';

  @override
  String get pairConfirmAddressUsb => 'Qua cáp USB';

  @override
  String get pairConfirmSourceWeb => 'Mở từ trang web';

  @override
  String pairConfirmAddress(String ip) {
    return 'Địa chỉ $ip';
  }

  @override
  String get pairConfirmAction => 'Ghép đôi';

  @override
  String get pairInvalidCode => 'Mã ghép đôi không hợp lệ';

  @override
  String get pairWrongNetwork => 'Mã này không thuộc mạng Wi-Fi hiện tại';

  @override
  String get clipSendTitle => 'Gửi clipboard lên máy tính';

  @override
  String get clipSendHint =>
      'Chép chữ đang copy trên điện thoại vào clipboard máy tính, chỉ khi bạn bấm';

  @override
  String get clipSent => 'Đã gửi vào clipboard máy tính';

  @override
  String get clipEmpty => 'Clipboard điện thoại không có chữ';

  @override
  String get clipTooLarge => 'Chữ vượt 64 KB';

  @override
  String get clipSecret => 'Có vẻ là secret, đã chặn';

  @override
  String get clipDenied => 'Máy tính đang không cho điều khiển từ xa';

  @override
  String get clipFailed => 'Không gửi được clipboard';

  @override
  String get clipReceived => 'Đã chép clipboard máy tính vào điện thoại';

  @override
  String get mediaPhoto => 'Thêm ảnh';

  @override
  String get mediaTakePhoto => 'Chụp ảnh';

  @override
  String get mediaChoosePhoto => 'Chọn từ thư viện';

  @override
  String get mediaSending => 'Đang gửi ảnh...';

  @override
  String get mediaSent =>
      'Ảnh đã lưu trong project, đường dẫn đã thêm vào tin nhắn';

  @override
  String get mediaMicHold => 'Giữ để nói';

  @override
  String get mediaMicHint =>
      'Giữ nút mic và nói. Chữ chỉ điền vào ô nhập, không tự gửi.';

  @override
  String get mediaMicListening => 'Đang nghe...';

  @override
  String get mediaMicDenied =>
      'Quyền micro đang tắt. Hãy bật trong cài đặt điện thoại.';

  @override
  String get mediaMicUnavailable =>
      'Điện thoại này không có nhận dạng giọng nói';

  @override
  String get mediaMicRefused => 'Chưa cho phép nhận dạng giọng nói online';

  @override
  String get mediaOnlineTitle => 'Dùng nhận dạng giọng nói online?';

  @override
  String get mediaOnlineBody =>
      'Điện thoại chưa có gói giọng nói offline cho ngôn ngữ này, nên giọng của bạn sẽ gửi tới dịch vụ nhận dạng của điện thoại. Chỉ hỏi một lần.';

  @override
  String get mediaOnlineAllow => 'Cho phép';

  @override
  String get mediaCameraDenied =>
      'Quyền camera đang tắt. Hãy bật trong cài đặt điện thoại.';

  @override
  String get mediaErrUnsupported => 'Không hỗ trợ định dạng ảnh này';

  @override
  String get mediaErrTooLarge => 'Ảnh vượt 8 MB';

  @override
  String get mediaErrBusy => 'Đang gửi một ảnh khác';

  @override
  String get mediaErrOffline => 'Mất kết nối khi đang gửi. Hãy thử lại.';

  @override
  String get mediaErrDenied =>
      'Máy tính không nhận ảnh. Hãy cập nhật Orrery trên máy tính và bật điều khiển từ xa.';

  @override
  String get mediaErrInterrupted => 'Việc gửi bị gián đoạn. Hãy thử lại.';

  @override
  String get mediaErrFailed => 'Không gửi được ảnh';

  @override
  String get mediaIgnoreTitle => 'Thêm .orrery/inbox/ vào .gitignore?';

  @override
  String get mediaIgnoreBody =>
      'Ảnh được lưu trong thư mục project .orrery/inbox/. Thêm vào .gitignore để ảnh không bị commit.';

  @override
  String get mediaIgnoreAdd => 'Thêm';

  @override
  String get mediaIgnoreSkip => 'Để sau';

  @override
  String get mediaIgnoreDone => 'Đã cập nhật .gitignore';

  @override
  String get mediaIgnoreAlready => '.gitignore đã có sẵn dòng này';

  @override
  String get queueTitle => 'Trả lời từng cái';

  @override
  String queueOpen(int n) {
    return 'Chờ bạn ($n)';
  }

  @override
  String queueCounter(int i, int n) {
    return '$i / $n';
  }

  @override
  String queueWaited(String time) {
    return 'Chờ $time';
  }

  @override
  String get queueReplyHint => 'Nhập câu trả lời';

  @override
  String get queueSend => 'Gửi';

  @override
  String get queueSkip => 'Bỏ qua';

  @override
  String get queueSnooze => 'Hoãn';

  @override
  String queueSnoozeMinutes(int n) {
    return '$n phút';
  }

  @override
  String get queueSnoozeHour => '1 giờ';

  @override
  String queueSnoozed(int n) {
    return 'Đã hoãn $n phút';
  }

  @override
  String get queueOpenPane => 'Mở pane';

  @override
  String queuePending(String label) {
    return 'Sắp gửi: $label';
  }

  @override
  String get queueSent => 'Đã gửi';

  @override
  String get queueStale => 'Câu hỏi đã đổi';

  @override
  String get queueStaleReload => 'Xem câu hỏi mới';

  @override
  String get queueGone => 'Đã trả lời trên máy tính';

  @override
  String get queueDone => 'Xong hết, không còn gì chờ bạn';

  @override
  String queueSkippedCount(int n) {
    return 'Đã bỏ qua $n';
  }

  @override
  String get queueReview => 'Xem lại';

  @override
  String get queueBack => 'Quay lại';

  @override
  String get queueNoChoice => 'Chọn trong pane';

  @override
  String get queueHint => 'Vuốt trái để bỏ qua, vuốt phải để hoãn 15 phút';

  @override
  String get queueHintSkip => 'Vuốt trái để bỏ qua';

  @override
  String queueMore(int n) {
    return 'Còn $n đang chờ';
  }

  @override
  String get queueHide => 'Ẩn';

  @override
  String get queueErrNotWaiting => 'Pane này không còn chờ';

  @override
  String get queueErrUseMenu => 'Câu hỏi này đã có lựa chọn, mở pane để xem';

  @override
  String get promptsStrip => 'Prompt đã lưu';

  @override
  String get promptsAdd => 'Prompt mới';

  @override
  String get promptsEditTitle => 'Sửa prompt';

  @override
  String get promptsEdit => 'Sửa';

  @override
  String get promptsDelete => 'Xoá';

  @override
  String get promptsSave => 'Lưu';

  @override
  String get promptsFieldTitle => 'Tiêu đề';

  @override
  String get promptsFieldBody => 'Nội dung prompt';

  @override
  String get promptsScopeAll => 'Mọi dự án';

  @override
  String get promptsScopeHere => 'Dự án này';

  @override
  String get promptsDeleteTitle => 'Xoá prompt này?';

  @override
  String get promptsDeleteBody => 'Prompt cũng bị xoá trên máy tính.';

  @override
  String promptsHidden(int count) {
    return '$count chỉ có trên máy tính';
  }

  @override
  String promptsMore(int count) {
    return 'Còn $count trên máy tính';
  }

  @override
  String get promptsRetry => 'Chưa tải được prompt, chạm để thử lại';

  @override
  String promptsMissing(String names) {
    return 'Giữ nguyên chữ: $names';
  }

  @override
  String get promptsTooLong => 'Ô nhập không đủ chỗ cho prompt này';

  @override
  String get promptsSaved => 'Đã lưu prompt';

  @override
  String get promptsDeleted => 'Đã xoá prompt';

  @override
  String get promptsErrSecret =>
      'Nội dung có vẻ chứa secret. Hãy giữ nó trên máy tính.';

  @override
  String get promptsErrTitle => 'Tiêu đề trống hoặc dài hơn 80 ký tự';

  @override
  String get promptsErrBody => 'Nội dung trống hoặc dài hơn 4000 ký tự';

  @override
  String get promptsErrFull => 'Thư viện đã đầy (200 prompt)';

  @override
  String get promptsErrNotFound => 'Prompt này không còn';

  @override
  String get promptsErrIo => 'Máy tính không lưu được';

  @override
  String awayTitle(String time, String ago) {
    return 'Từ $time ($ago trước)';
  }

  @override
  String awayDone(int n) {
    return 'Xong $n';
  }

  @override
  String awayWaiting(int n) {
    return 'Chờ bạn $n';
  }

  @override
  String awayFailed(int n) {
    return 'Lỗi $n';
  }

  @override
  String awayAgentsDone(int n) {
    return 'Agent con xong $n';
  }

  @override
  String awayAgentsFailed(int n) {
    return 'Agent con lỗi $n';
  }

  @override
  String awayCompact(int n) {
    return 'Compact $n';
  }

  @override
  String get awaySeen => 'Đã xem';

  @override
  String get awayPartial => 'Số liệu có thể thiếu';

  @override
  String get queueMaybeSent => 'Có thể đã gửi. Chỉ gửi lại nếu chưa tới.';

  @override
  String connPhoneOffline(String name) {
    return '$name: điện thoại đang mất mạng.';
  }

  @override
  String connLinkDown(String name, String reason) {
    return '$name: $reason';
  }

  @override
  String connUnreachable(String name) {
    return 'Không kết nối được $name.';
  }

  @override
  String connSilent(String name) {
    return '$name đã nhận kết nối nhưng không phản hồi lệnh. Mở cửa sổ Orrery trên máy đó.';
  }

  @override
  String offlineRetryIn(int seconds, int attempt) {
    return 'Nối lại sau $seconds giây, lần thứ $attempt';
  }

  @override
  String get offlineReconnecting => 'Đang nối lại...';

  @override
  String offlineDataAge(String age) {
    return 'Dữ liệu cũ $age';
  }

  @override
  String pushTitleWithMachine(String machine, String title) {
    return '$machine: $title';
  }

  @override
  String get readOpen => 'Đọc';

  @override
  String get readOpenHint => 'Đọc output dạng văn bản';

  @override
  String get readTitle => 'Chế độ Đọc';

  @override
  String get readBack => 'Về terminal';

  @override
  String get readSearch => 'Tìm';

  @override
  String get readNoMatch => 'Không thấy';

  @override
  String get readPrev => 'Kết quả trước';

  @override
  String get readNext => 'Kết quả sau';

  @override
  String get readJumpError => 'Tới dòng lỗi';

  @override
  String get readNoError => 'Không có dòng lỗi';

  @override
  String get readCopyAll => 'Chép hết';

  @override
  String get readCopied => 'Đã chép';

  @override
  String get readEmpty => 'Chưa có gì để đọc';

  @override
  String readLastLines(int n) {
    return '$n dòng cuối';
  }

  @override
  String readMatchCount(int i, int n) {
    return '$i trên $n';
  }

  @override
  String get termKeysLabel => 'Phím terminal';

  @override
  String get shareTitle => 'Chia sẻ vào session';

  @override
  String get sharePreview => 'Xem trước';

  @override
  String get shareMachine => 'Máy tính';

  @override
  String get sharePane => 'Session';

  @override
  String get shareOffline => 'Offline';

  @override
  String get shareConnecting => 'Đang nối';

  @override
  String get shareNoMachine => 'Chưa ghép máy nào';

  @override
  String get shareNoPane => 'Máy này chưa có session để chèn';

  @override
  String get shareInsert => 'Chèn';

  @override
  String get shareHint => 'Chèn vào ô nhập, chưa gửi.';

  @override
  String get shareInserted => 'Đã chèn, chưa gửi';

  @override
  String get shareImage => 'Ảnh';

  @override
  String get shareNoUpload => 'Máy này chưa nhận được ảnh';

  @override
  String shareSecretFound(int n) {
    return 'Thấy $n chỗ có vẻ là secret';
  }

  @override
  String get shareSecretDrop => 'Bỏ';

  @override
  String shareTruncated(int kb) {
    return 'Đã cắt còn $kb KB';
  }

  @override
  String get shareTooLarge => 'Quá lớn để chia sẻ';

  @override
  String get shareUnsupported => 'Chưa hỗ trợ loại nội dung này';

  @override
  String get shareEmpty => 'Không có gì để chia sẻ';

  @override
  String get reviewHint => 'Ghi chú ngắn cho agent';

  @override
  String reviewLineTitle(int line) {
    return 'Dòng $line';
  }

  @override
  String reviewOldLineTitle(int line) {
    return 'Dòng cũ $line';
  }

  @override
  String get reviewSave => 'Lưu';

  @override
  String get reviewRemove => 'Xoá comment';

  @override
  String reviewCount(int count) {
    return '$count comment';
  }

  @override
  String get reviewSend => 'Gửi cho agent';

  @override
  String get reviewNotSent => 'Chưa gửi, bấm gửi để giao agent.';

  @override
  String get reviewPromptHead => 'Xử lý các góp ý review sau:';

  @override
  String get reviewMark => 'Đánh dấu đã xem';

  @override
  String get reviewUnmark => 'Bỏ đánh dấu đã xem';

  @override
  String get reviewSeen => 'Đã xem';

  @override
  String reviewPage(int index, int total) {
    return '$index / $total';
  }

  @override
  String reviewHunkShow(int count) {
    return 'Hiện $count dòng';
  }

  @override
  String get reviewNoChat => 'Agent này chưa có khung chat. Mở chat trước.';

  @override
  String reviewLeft(int count) {
    return 'Còn $count comment cho lần gửi sau';
  }

  @override
  String get reviewPickAgent => 'Gửi review cho agent nào?';

  @override
  String get reviewHasComment => 'Có comment';

  @override
  String get sleepTitle => 'Chế độ đi ngủ';

  @override
  String get sleepHint => 'Ban đêm báo im lặng, vẫn được ghi lại.';

  @override
  String get sleepStart => 'Bắt đầu';

  @override
  String get sleepEnd => 'Kết thúc';

  @override
  String get sleepKeepWaiting => 'Vẫn báo khi chờ quyền';

  @override
  String get sleepKeepError => 'Vẫn báo khi lỗi';

  @override
  String get sleepQuietChannel => 'Thông báo im lặng';

  @override
  String get sleepDigestChannel => 'Bản tin sáng';

  @override
  String get sleepDigestTitle => 'Bản tin sáng';

  @override
  String sleepDigestBody(String parts) {
    return 'Đêm qua: $parts';
  }

  @override
  String sleepPartDone(int count) {
    return '$count xong';
  }

  @override
  String sleepPartError(int count) {
    return '$count lỗi';
  }

  @override
  String sleepPartWaiting(int count) {
    return '$count chờ bạn';
  }

  @override
  String get updTitle => 'Cập nhật';

  @override
  String updVersion(String v) {
    return 'Phiên bản $v';
  }

  @override
  String get updCheck => 'Kiểm tra cập nhật';

  @override
  String get updChecking => 'Đang kiểm tra';

  @override
  String get updUpToDate => 'Bạn đang dùng bản mới nhất.';

  @override
  String get updOffline => 'Không có mạng. Thử lại.';

  @override
  String get updFailed => 'Không kiểm tra được. Thử lại.';

  @override
  String updAvailable(String v) {
    return 'Có bản $v';
  }

  @override
  String get updInstall => 'Tải và cài';

  @override
  String get updNoApk => 'Bản này chưa có file Android.';

  @override
  String get updNoDigest => 'File này chưa có mã kiểm tra nên không cài.';

  @override
  String updDownloading(int percent) {
    return 'Đang tải $percent%';
  }

  @override
  String get updErrNetwork => 'Không tải được từ GitHub. Thử lại.';

  @override
  String get updDismiss => 'Ẩn';

  @override
  String get qdTitle => 'Máy test';

  @override
  String get qdNoAdb => 'Máy tính chưa có adb.';

  @override
  String get qdNoDevices =>
      'Chưa có máy test nào online. Cắm cáp USB hoặc kết nối trong Devices trên máy tính.';

  @override
  String get qdNoApps =>
      'Chưa có bản build. Chạy app một lần từ Run trên máy tính.';

  @override
  String get qdApp => 'Bản build';

  @override
  String get qdOnline => 'Online';

  @override
  String get qdNotReady => 'Chưa sẵn sàng';

  @override
  String get qdEmulator => 'Emulator';

  @override
  String get qdInstall => 'Cài bản mới nhất';

  @override
  String get qdLaunch => 'Mở app';

  @override
  String get qdShot => 'Chụp';

  @override
  String get qdClear => 'Xoá dữ liệu';

  @override
  String get qdReinstall => 'Cài lại';

  @override
  String get qdLog => 'Run log';

  @override
  String get qdLocked =>
      'Chỉ điện thoại có quyền Toàn quyền mới điều khiển được máy test. Đổi trong Settings, Remote trên máy tính.';

  @override
  String get qdNoShot => 'Chưa có ảnh chụp';

  @override
  String qdShotAt(String time) {
    return 'Chụp lúc $time';
  }

  @override
  String qdShotLabel(String device) {
    return 'Ảnh chụp gần nhất của $device';
  }

  @override
  String get qdOpened => 'Đã mở app';

  @override
  String get qdDone => 'Xong';

  @override
  String get qdAuthFailed => 'Chưa xác nhận trên điện thoại.';

  @override
  String qdActionOn(String action, String device) {
    return '$action, $device';
  }

  @override
  String get qdErrNotConnected => 'Thiết bị chưa kết nối.';

  @override
  String get qdErrNoApk => 'Bản build này không có APK để cài.';

  @override
  String get qdErrNoLauncher => 'App không có màn mở.';

  @override
  String get qdErrLaunch => 'App không mở được.';

  @override
  String get qdErrSecure => 'Màn hình đang được bảo vệ, không chụp được.';

  @override
  String get qdErrCapture => 'Không chụp được màn hình.';

  @override
  String get qdErrSignature => 'Chữ ký khác app đang cài. Dùng Cài lại.';

  @override
  String get qdErrStorage => 'Thiết bị hết dung lượng.';

  @override
  String get qdErrDowngrade => 'Bản đang cài mới hơn. Dùng Cài lại.';

  @override
  String get qdErrUnauthorized => 'Cho phép USB debugging trên thiết bị trước.';

  @override
  String get qdErrAdb => 'Máy tính chưa có adb.';

  @override
  String qdErrAction(String code) {
    return 'Thao tác thất bại ($code).';
  }

  @override
  String get bootFailedTitle => 'Không khởi động được';

  @override
  String get bootFailedBody =>
      'Orrery Remote chưa khởi động xong. Hãy thử lại.';

  @override
  String get bootRetry => 'Thử lại';

  @override
  String get msTitle => 'Trạng thái các máy';

  @override
  String get msNoMachines => 'Chưa ghép máy nào.';

  @override
  String get msNoProjects => 'Máy này chưa mở project nào.';

  @override
  String msAhead(int count) {
    return '$count commit chưa push';
  }

  @override
  String msBehind(int count) {
    return '$count commit chưa pull';
  }

  @override
  String msHandoffLine(String name, String time) {
    return '$name, $time trước';
  }

  @override
  String msPipeline(int count) {
    return 'Pipeline còn $count phase';
  }

  @override
  String get msOpenHandoff => 'Mở handoff trên máy này';

  @override
  String get msNeedFull => 'Cần quyền Toàn quyền cho điện thoại này.';

  @override
  String get msPickPane => 'Chọn pane';

  @override
  String get msPrefilled => 'Đã điền sẵn trên máy, bấm Enter trên máy để chạy.';

  @override
  String get apkViaWifi => 'Qua Wi-Fi';

  @override
  String get apkViaRelay => 'Qua relay';

  @override
  String apkVersionLine(String v) {
    return 'Phiên bản $v';
  }

  @override
  String get apkErrRelay => 'Không nối được máy tính qua relay. Thử lại.';

  @override
  String get chatManageMachines => 'Quản lý máy';

  @override
  String get chatReplyOpen => 'Trả lời';

  @override
  String get roleViewOnly => 'Máy này chỉ cho xem';

  @override
  String get roleNeedFull => 'Cần quyền full trên máy tính';

  @override
  String get roleNeedFullShell =>
      'Tin bắt đầu bằng ! cần quyền full trên máy tính';

  @override
  String get roleNoChat => 'Cần quyền chat trên máy tính';

  @override
  String get pushAlertsChannel => 'Cảnh báo';

  @override
  String get pushFixedClashTitle => 'Đụng file xuyên project';

  @override
  String get pushFixedClashBody =>
      'Hai project vừa sửa cùng một file. Mở Orrery trên máy tính.';

  @override
  String get pushFixedCrashTitle => 'App bị crash trên máy test';

  @override
  String get pushFixedCrashBody => 'Mở Orrery để xem crash.';

  @override
  String get pipTitle => 'Pipeline và gói việc';

  @override
  String get pipEmpty =>
      'Chưa thấy pipeline hay gói việc nào trong project của các pane đang mở.';

  @override
  String get pipColWaiting => 'Chờ';

  @override
  String get pipColRunning => 'Đang chạy';

  @override
  String get pipColTodo => 'Chưa làm';

  @override
  String get pipColDone => 'Xong';

  @override
  String pipReasonGate(String note) {
    return 'Cổng $note';
  }

  @override
  String pipReasonFailed(String note) {
    return 'Lỗi: $note';
  }

  @override
  String get pipReasonFailedBare => 'Phase lỗi';

  @override
  String get pipReasonStopped => 'Pipeline đã dừng';

  @override
  String get pipReasonAgent => 'Agent đang chờ';

  @override
  String get pipReasonPartial => 'Báo cáo: làm dở';

  @override
  String get pipReasonBlocked => 'Báo cáo: bị chặn';

  @override
  String pipPhasesDone(int done, int total) {
    return 'Xong $done trên $total phase';
  }

  @override
  String pipDiffStat(int files, int added, int removed) {
    return '$files file, +$added -$removed';
  }

  @override
  String get pipMerge => 'Điền sẵn lệnh merge';

  @override
  String get pipMergeFilled =>
      'Đã gõ sẵn trên máy, bấm Enter trên máy để merge.';

  @override
  String get pipOpenPane => 'Mở pane';

  @override
  String get pipPaneGone => 'Pane này không còn mở.';

  @override
  String get pipNeedFull => 'Merge cần quyền Toàn quyền.';

  @override
  String get stlTitle => 'Subagent theo thời gian';

  @override
  String get errRoleDenied =>
      'Quyền của điện thoại này không cho phép thao tác này';

  @override
  String get adoptTag => 'Ngoài Orrery';

  @override
  String get adoptButton => 'Mở trong Orrery';

  @override
  String get adoptTitleIdle => 'Mở trong Orrery?';

  @override
  String get adoptTitleBusy => 'Mở trong Orrery khi rảnh?';

  @override
  String get adoptTitleAsking => 'Trả lời ở terminal ngoài trước';

  @override
  String get adoptTitleGone => 'Mở trong Orrery?';

  @override
  String get adoptBodyIdle =>
      'Orrery sẽ đóng agent ở terminal ngoài rồi mở lại đúng session đó trong pane Orrery. Lịch sử giữ nguyên.';

  @override
  String get adoptBodyBusy =>
      'Agent đang chạy. Orrery chờ tới khi agent rảnh, rồi mới đóng ở terminal ngoài và mở lại session trong pane. Lịch sử giữ nguyên.';

  @override
  String get adoptBodyAsking =>
      'Agent đang chờ câu trả lời. Hãy trả lời ở terminal ngoài trước. Orrery không đóng khi còn câu hỏi.';

  @override
  String get adoptBodyGone =>
      'Agent đã thoát ở terminal ngoài. Orrery mở thẳng session trong pane. Lịch sử giữ nguyên.';

  @override
  String get adoptConfirmIdle => 'Đóng và mở';

  @override
  String get adoptConfirmBusy => 'Chờ rồi mở';

  @override
  String get adoptConfirmAsking => 'Chờ rồi mở';

  @override
  String get adoptConfirmGone => 'Mở';

  @override
  String get adoptStageWaiting => 'Đang chờ agent rảnh';

  @override
  String get adoptStageAsking => 'Đang chờ câu trả lời ở terminal ngoài';

  @override
  String get adoptStageStopping => 'Đang đóng agent ở terminal ngoài';

  @override
  String get adoptStageOpen => 'Đã mở pane trên máy tính';

  @override
  String get adoptStageFailed => 'Không mở được trong Orrery';

  @override
  String get adoptStageCanceled => 'Đã huỷ';

  @override
  String get adoptWaitingHint =>
      'Chưa đóng gì cho tới khi agent rảnh. Có thể ẩn bảng này và dùng app tiếp.';

  @override
  String get adoptOpenedHint =>
      'Session đang chạy trong pane Orrery. Chat, trả lời và thông báo dùng như thường.';

  @override
  String get adoptCancel => 'Huỷ';

  @override
  String get adoptClose => 'Đóng';

  @override
  String get adoptHide => 'Ẩn';

  @override
  String get adoptErrInPane => 'Session này đã nằm trong pane Orrery';

  @override
  String get adoptErrChanged =>
      'Session đã mất hoặc đã đổi. Xem lại danh sách rồi thử lại';

  @override
  String get adoptErrNoResume => 'Session này không mở lại được trong Orrery';

  @override
  String get adoptErrSelf =>
      'Agent này đang chạy chính Orrery nên không đóng được';

  @override
  String get adoptErrUnavailable => 'Hãy mở cửa sổ Orrery trên máy tính trước';

  @override
  String get adoptErrNewTurn => 'Có turn mới bắt đầu. Thử lại khi agent rảnh';

  @override
  String get adoptErrTimeout => 'Agent bận quá 30 phút. Đã dừng chờ';

  @override
  String get adoptErrStuck => 'Agent không thoát trong 10 giây';

  @override
  String get adoptErrStopping => 'Đang đóng rồi, không huỷ được nữa';
}
