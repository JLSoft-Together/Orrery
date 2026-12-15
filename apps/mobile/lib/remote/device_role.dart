enum DeviceRole {
  view,
  chat,
  full;

  bool get canChat => this != view;

  bool get canFull => this == full;
}

DeviceRole parseDeviceRole(Object? raw) {
  if (raw == null) return DeviceRole.full;
  return switch (raw) {
    'full' => DeviceRole.full,
    'chat' => DeviceRole.chat,
    _ => DeviceRole.view,
  };
}

DeviceRole roleOfHelloMap(Map<String, dynamic>? hello) =>
    parseDeviceRole(hello?['role']);

bool isShellText(String text) => text.trimLeft().startsWith('!');

bool canSendText(DeviceRole role, String text) =>
    isShellText(text) ? role.canFull : role.canChat;

bool isRoleDenied(String? detail) => detail == 'role';
