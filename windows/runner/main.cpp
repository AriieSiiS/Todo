#include <flutter/dart_project.h>
#include <flutter/flutter_view_controller.h>
#include <propkey.h>
#include <propvarutil.h>
#include <shobjidl.h>
#include <shlobj.h>
#include <shellapi.h>
#include <windows.h>
#include <wrl/client.h>

#include <string>
#include <vector>
#include <algorithm>

#include "flutter_window.h"
#include "shell_bridge.h"
#include "utils.h"

namespace {

#define RETURN_IF_FAILED(expr)        \
  {                                   \
    const HRESULT hr__ = (expr);      \
    if (FAILED(hr__)) {               \
      return hr__;                    \
    }                                 \
  }

constexpr wchar_t kTodoAppId[] = L"AlejandroAfonso.Todo.App";
constexpr wchar_t kTodoNotificationClsid[] =
    L"{cf7b9a93-31fc-45c5-8cee-31f61b7aac84}";
constexpr wchar_t kTodoSingleInstanceMutex[] =
    L"Local\\AlejandroAfonso.Todo.SingleInstance";
constexpr wchar_t kTodoWindowClass[] = L"FLUTTER_RUNNER_WIN32_WINDOW";
constexpr wchar_t kTodoWindowTitle[] = L"FLUTTER (respaldo)";

struct JumpTaskDefinition {
  const wchar_t* title;
  const wchar_t* arguments;
  const wchar_t* description;
};

std::wstring GetExecutablePath() {
  std::wstring path(MAX_PATH, L'\0');
  const auto size = ::GetModuleFileNameW(nullptr, path.data(), static_cast<DWORD>(path.size()));
  path.resize(size);
  return path;
}

HRESULT CreateShellLink(const std::wstring& executable_path,
                        const JumpTaskDefinition& definition,
                        IShellLinkW** shell_link) {
  Microsoft::WRL::ComPtr<IShellLinkW> link;
  RETURN_IF_FAILED(::CoCreateInstance(CLSID_ShellLink, nullptr, CLSCTX_INPROC_SERVER,
                                      IID_PPV_ARGS(&link)));
  RETURN_IF_FAILED(link->SetPath(executable_path.c_str()));
  RETURN_IF_FAILED(link->SetArguments(definition.arguments));
  RETURN_IF_FAILED(link->SetDescription(definition.description));
  RETURN_IF_FAILED(link->SetIconLocation(executable_path.c_str(), 0));

  Microsoft::WRL::ComPtr<IPropertyStore> property_store;
  RETURN_IF_FAILED(link.As(&property_store));

  PROPVARIANT title;
  RETURN_IF_FAILED(::InitPropVariantFromString(definition.title, &title));
  RETURN_IF_FAILED(property_store->SetValue(PKEY_Title, title));
  RETURN_IF_FAILED(property_store->Commit());
  ::PropVariantClear(&title);

  *shell_link = link.Detach();
  return S_OK;
}

HRESULT ConfigureJumpList() {
  RETURN_IF_FAILED(::SetCurrentProcessExplicitAppUserModelID(kTodoAppId));

  Microsoft::WRL::ComPtr<ICustomDestinationList> destination_list;
  RETURN_IF_FAILED(::CoCreateInstance(CLSID_DestinationList, nullptr, CLSCTX_INPROC_SERVER,
                                      IID_PPV_ARGS(&destination_list)));
  RETURN_IF_FAILED(destination_list->SetAppID(kTodoAppId));

  UINT slots = 0;
  Microsoft::WRL::ComPtr<IObjectArray> removed_items;
  RETURN_IF_FAILED(destination_list->BeginList(&slots, IID_PPV_ARGS(&removed_items)));

  Microsoft::WRL::ComPtr<IObjectCollection> tasks;
  RETURN_IF_FAILED(::CoCreateInstance(CLSID_EnumerableObjectCollection, nullptr, CLSCTX_INPROC_SERVER,
                                      IID_PPV_ARGS(&tasks)));

  const std::wstring executable_path = GetExecutablePath();
  const JumpTaskDefinition definitions[] = {
      {L"Hoy", L"--section=today", L"Abrir la vista de hoy"},
      {L"Calendario", L"--section=calendar", L"Abrir el calendario semanal"},
      {L"Proyectos", L"--section=projects", L"Abrir la vista de proyectos"},
      {L"Nueva tarea", L"--new-task", L"Abrir la app creando una tarea"},
      {L"Captura rápida", L"--quick-capture", L"Apuntar una nota al instante"},
      {L"Modo mini", L"--compact", L"Abrir la vista mini de Hoy"},
      {L"Nuevo proyecto", L"--new-project", L"Abrir la app creando un proyecto"},
      {L"Ajustes", L"--section=settings", L"Abrir los ajustes"},
  };

  for (const auto& definition : definitions) {
    Microsoft::WRL::ComPtr<IShellLinkW> link;
    RETURN_IF_FAILED(CreateShellLink(executable_path, definition, &link));
    RETURN_IF_FAILED(tasks->AddObject(link.Get()));
  }

  Microsoft::WRL::ComPtr<IObjectArray> tasks_array;
  RETURN_IF_FAILED(tasks.As(&tasks_array));
  RETURN_IF_FAILED(destination_list->AddUserTasks(tasks_array.Get()));
  RETURN_IF_FAILED(destination_list->CommitList());
  return S_OK;
}

void RegisterNotificationActivator() {
  const std::wstring key_path =
      std::wstring(L"Software\\Classes\\CLSID\\") +
      kTodoNotificationClsid + L"\\LocalServer32";
  HKEY key = nullptr;
  if (::RegCreateKeyExW(HKEY_CURRENT_USER, key_path.c_str(), 0, nullptr, 0,
                        KEY_WRITE, nullptr, &key, nullptr) != ERROR_SUCCESS) {
    return;
  }

  const std::wstring command = L"\"" + GetExecutablePath() +
                               L"\" -ToastActivated";
  ::RegSetValueExW(
      key, nullptr, 0, REG_SZ,
      reinterpret_cast<const BYTE*>(command.c_str()),
      static_cast<DWORD>((command.size() + 1) * sizeof(wchar_t)));
  ::RegCloseKey(key);
}

HRESULT EnsureNotificationShortcut() {
  PWSTR programs_path = nullptr;
  RETURN_IF_FAILED(::SHGetKnownFolderPath(
      FOLDERID_Programs, KF_FLAG_DEFAULT, nullptr, &programs_path));
  const std::wstring todo_directory =
      std::wstring(programs_path) + L"\\Todo";
  ::CoTaskMemFree(programs_path);
  ::CreateDirectoryW(todo_directory.c_str(), nullptr);

  const std::wstring executable_path = GetExecutablePath();
  const auto separator = executable_path.find_last_of(L"\\/");
  const std::wstring working_directory =
      separator == std::wstring::npos
          ? std::wstring()
          : executable_path.substr(0, separator);

  Microsoft::WRL::ComPtr<IShellLinkW> shortcut;
  RETURN_IF_FAILED(::CoCreateInstance(CLSID_ShellLink, nullptr,
                                      CLSCTX_INPROC_SERVER,
                                      IID_PPV_ARGS(&shortcut)));
  RETURN_IF_FAILED(shortcut->SetPath(executable_path.c_str()));
  RETURN_IF_FAILED(shortcut->SetWorkingDirectory(working_directory.c_str()));
  RETURN_IF_FAILED(shortcut->SetDescription(L"Abrir Todo"));
  RETURN_IF_FAILED(shortcut->SetIconLocation(executable_path.c_str(), 0));

  Microsoft::WRL::ComPtr<IPropertyStore> property_store;
  RETURN_IF_FAILED(shortcut.As(&property_store));

  PROPVARIANT app_id;
  RETURN_IF_FAILED(::InitPropVariantFromString(kTodoAppId, &app_id));
  const HRESULT app_id_result =
      property_store->SetValue(PKEY_AppUserModel_ID, app_id);
  ::PropVariantClear(&app_id);
  RETURN_IF_FAILED(app_id_result);

  CLSID activator_clsid;
  RETURN_IF_FAILED(
      ::CLSIDFromString(kTodoNotificationClsid, &activator_clsid));
  PROPVARIANT toast_activator;
  RETURN_IF_FAILED(
      ::InitPropVariantFromCLSID(activator_clsid, &toast_activator));
  const HRESULT activator_result = property_store->SetValue(
      PKEY_AppUserModel_ToastActivatorCLSID, toast_activator);
  ::PropVariantClear(&toast_activator);
  RETURN_IF_FAILED(activator_result);
  RETURN_IF_FAILED(property_store->Commit());

  Microsoft::WRL::ComPtr<IPersistFile> persist_file;
  RETURN_IF_FAILED(shortcut.As(&persist_file));
  const std::wstring shortcut_path = todo_directory + L"\\Todo.lnk";
  RETURN_IF_FAILED(persist_file->Save(shortcut_path.c_str(), TRUE));
  return S_OK;
}

std::string ImportantAlarmIdFromArguments(
    const std::vector<std::string>& arguments) {
  constexpr char prefix[] = "--important-alarm=";
  for (const auto& argument : arguments) {
    if (argument.rfind(prefix, 0) == 0) {
      return argument.substr(sizeof(prefix) - 1);
    }
  }
  return std::string();
}

// Primer argumento de arranque que la instancia abierta sabe atender.
std::string LaunchArgumentFromArguments(
    const std::vector<std::string>& arguments) {
  for (const auto& argument : arguments) {
    if (argument == "--quick-capture" || argument == "--compact" ||
        argument == "--new-task" || argument == "--new-project" ||
        argument == "--new-category" || argument.rfind("--section=", 0) == 0) {
      return argument;
    }
  }
  return std::string();
}

bool FocusExistingInstance(const std::string& important_alarm_id,
                           const std::string& launch_argument) {
  HWND window = ::FindWindowW(kTodoWindowClass, kTodoWindowTitle);
  if (window == nullptr) {
    return false;
  }
  if (!important_alarm_id.empty()) {
    COPYDATASTRUCT data{};
    data.dwData = 0x544F444F;
    data.cbData = static_cast<DWORD>(important_alarm_id.size() + 1);
    data.lpData = const_cast<char*>(important_alarm_id.c_str());
    ::SendMessageW(window, WM_COPYDATA, 0,
                   reinterpret_cast<LPARAM>(&data));
    ::ShowWindow(window, SW_RESTORE);
  } else if (!launch_argument.empty()) {
    COPYDATASTRUCT data{};
    data.dwData = ShellBridge::kLaunchArgumentData;
    data.cbData = static_cast<DWORD>(launch_argument.size() + 1);
    data.lpData = const_cast<char*>(launch_argument.c_str());
    ::SendMessageW(window, WM_COPYDATA, 0, reinterpret_cast<LPARAM>(&data));
    if (::IsIconic(window) || !::IsWindowVisible(window)) {
      ::ShowWindow(window, SW_RESTORE);
    }
  } else {
    ::ShowWindow(window, SW_MAXIMIZE);
  }
  ::SetForegroundWindow(window);
  return true;
}

}  // namespace

int APIENTRY wWinMain(_In_ HINSTANCE instance, _In_opt_ HINSTANCE prev,
                      _In_ wchar_t *command_line, _In_ int show_command) {
  std::vector<std::string> command_line_arguments =
      GetCommandLineArguments();
  const std::string important_alarm_id =
      ImportantAlarmIdFromArguments(command_line_arguments);

  HANDLE single_instance_mutex =
      ::CreateMutexW(nullptr, TRUE, kTodoSingleInstanceMutex);
  if (single_instance_mutex != nullptr &&
      ::GetLastError() == ERROR_ALREADY_EXISTS) {
    FocusExistingInstance(important_alarm_id,
                          LaunchArgumentFromArguments(command_line_arguments));
    ::CloseHandle(single_instance_mutex);
    return EXIT_SUCCESS;
  }

  if (!::AttachConsole(ATTACH_PARENT_PROCESS) && ::IsDebuggerPresent()) {
    CreateAndAttachConsole();
  }

  ::CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
  RegisterNotificationActivator();
  EnsureNotificationShortcut();
  ConfigureJumpList();

  flutter::DartProject project(L"data");

  project.set_dart_entrypoint_arguments(std::move(command_line_arguments));

  FlutterWindow window(project);
  Win32Window::Point origin(36, 28);
  Win32Window::Size size = important_alarm_id.empty()
                              ? Win32Window::Size(1660, 960)
                              : Win32Window::Size(520, 340);
  if (!window.Create(L"todo", origin, size)) {
    return EXIT_FAILURE;
  }
  window.SetQuitOnClose(true);

  ::MSG msg;
  while (::GetMessage(&msg, nullptr, 0, 0)) {
    ::TranslateMessage(&msg);
    ::DispatchMessage(&msg);
  }

  ::CoUninitialize();
  if (single_instance_mutex != nullptr) {
    ::ReleaseMutex(single_instance_mutex);
    ::CloseHandle(single_instance_mutex);
  }
  return EXIT_SUCCESS;
}
