#include "backend.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonValue>
#include <QProcess>
#include <QStandardPaths>
#include <QTimer>

#include <cstdio>

namespace {

const QStringList kProfileLabels{"配置 1", "配置 2", "配置 3"};

QStringList parseServerArgs(const QStringList &args)
{
    QStringList out;
    for (qsizetype index = 0; index < args.size(); ++index) {
        const QString value = args.at(index);
        if (value == "--keyboard" || value == "--mouse" || value == "--headset") {
            out.append(value);
        } else if (value == "--device" && index + 1 < args.size()) {
            out.append("--device");
            out.append(args.at(++index));
        }
    }
    return out;
}

QString findBinary()
{
    const QString override = qEnvironmentVariable("MCHOSE_BIN");
    if (!override.isEmpty() && QFileInfo::exists(override))
        return override;

    // Prefer the checkout's build (gui/build/mchose-gui) so a stale installed
    // binary does not hide new RPC methods such as devices --json.
    const QString local =
        QDir(QCoreApplication::applicationDirPath()).absoluteFilePath("../../target/release/mchose");
    if (QFileInfo::exists(local))
        return local;
    if (QFileInfo::exists("/usr/bin/mchose"))
        return "/usr/bin/mchose";
    const QString found = QStandardPaths::findExecutable("mchose");
    if (!found.isEmpty())
        return found;
    const QString installed = QDir::homePath() + "/.local/bin/mchose";
    if (QFileInfo::exists(installed))
        return installed;
    return {};
}

} // namespace

Backend::Backend(QObject *parent)
    : QObject(parent)
    , m_bin(findBinary())
    , m_serverArgs(parseServerArgs(QCoreApplication::arguments().mid(1)))
    , m_proc(new QProcess(this))
    , m_timeout(new QTimer(this))
{
    m_proc->setProcessChannelMode(QProcess::SeparateChannels);
    connect(m_proc, &QProcess::readyReadStandardOutput, this, &Backend::onStdout);
    connect(m_proc, &QProcess::readyReadStandardError, this, &Backend::onStderr);
    connect(m_proc, qOverload<int, QProcess::ExitStatus>(&QProcess::finished), this,
            [this](int exitCode, QProcess::ExitStatus) { onFinished(exitCode); });
    connect(m_proc, &QProcess::errorOccurred, this, &Backend::onProcessError);

    m_timeout->setSingleShot(true);
    m_timeout->setInterval(20000);
    connect(m_timeout, &QTimer::timeout, this, &Backend::onTimeout);

    if (m_bin.isEmpty()) {
        m_error = QStringLiteral(
            "找不到 mchose 可执行文件。请先运行 ./install.sh，"
            "或设置 MCHOSE_BIN 指向 target/release/mchose。");
    } else {
        loadDevices();
    }
}

Backend::~Backend()
{
    shutdown();
}

// ------------------------------------------------------------------ read-only

bool Backend::deviceAvailable() const
{
    return !m_state.isEmpty();
}

QString Backend::name() const
{
    return m_state.value("name").toString(QStringLiteral("未连接"));
}

QString Backend::firmware() const
{
    return m_state.value("firmware").toString();
}

QString Backend::connection() const
{
    return m_state.value("connection").toString();
}

QString Backend::devicePath() const
{
    return m_state.value("device").toString();
}

QStringList Backend::deviceOptions() const
{
    QStringList out;
    for (const QJsonValue &value : m_devices)
        out.append(value.toObject().value("label").toString(QStringLiteral("?")));
    return out;
}

int Backend::deviceIndex() const
{
    return qMax(0, m_deviceIndex);
}

int Backend::battery() const
{
    return m_state.value("battery").toInt();
}

bool Backend::charging() const
{
    return m_state.value("charging").toBool();
}

QString Backend::chargeStatus() const
{
    const QString status = m_state.value("charge_status").toString();
    if (!status.isEmpty())
        return status;
    return charging() ? QStringLiteral("充电中") : QString();
}

bool Backend::connected() const
{
    return m_state.value("connected").toBool();
}

QVariantList Backend::dpiValues() const
{
    QVariantList out;
    for (int value : m_dpi)
        out.append(value);
    return out;
}

int Backend::dpiMax() const
{
    return m_state.value("dpi_max").toInt(42000);
}

int Backend::enabledStages() const
{
    return m_state.value("enabled_stages").toInt(6);
}

QStringList Backend::rateOptions() const
{
    QStringList out;
    for (const QJsonValue &value : m_state.value("rates").toArray())
        out.append(QStringLiteral("%1 Hz").arg(value.toInt()));
    return out;
}

QStringList Backend::sleepOptions() const
{
    QStringList out;
    if (isKeyboard()) {
        for (int value : m_sleepValues)
            out.append(value == 0 ? QStringLiteral("关闭")
                                  : QStringLiteral("%1 分钟").arg(value));
        return out;
    }
    return {"关闭", "1 分钟", "3 分钟", "5 分钟", "10 分钟", "30 分钟", "60 分钟"};
}

QStringList Backend::lodOptions() const
{
    QStringList out;
    for (const QJsonValue &value : m_state.value("lods").toArray())
        out.append(value.toObject().value("label").toString(QStringLiteral("?")));
    return out;
}

QStringList Backend::profileOptions() const
{
    return kProfileLabels;
}

bool Backend::isKeyboard() const
{
    return m_state.value("kind").toString() == "keyboard";
}

bool Backend::isHeadset() const
{
    return m_state.value("kind").toString() == "headset";
}

QStringList Backend::audioOptions() const
{
    QStringList out;
    for (const QJsonValue &value : m_audioModes)
        out.append(value.toObject().value("name").toString(QStringLiteral("?")));
    return out;
}

QStringList Backend::lightOptions() const
{
    QStringList out;
    for (const QJsonValue &value : m_lightModes)
        out.append(value.toObject().value("name").toString(QStringLiteral("?")));
    return out;
}

QStringList Backend::latencyOptions() const
{
    return {QStringLiteral("标准模式"), QStringLiteral("速度模式")};
}

bool Backend::busy() const
{
    return m_busy;
}

QString Backend::statusMessage() const
{
    return m_message;
}

QString Backend::errorMessage() const
{
    return m_error;
}

// ------------------------------------------------------------------- setters

int Backend::activeStage() const { return m_activeStage; }

void Backend::setActiveStage(int value)
{
    value = qBound(0, value, 5);
    if (value != m_activeStage) {
        m_activeStage = value;
        emit dataChanged();
    }
}

int Backend::rateIndex() const { return m_rateIndex; }

void Backend::setRateIndex(int value)
{
    if (value >= 0 && value < m_state.value("rates").toArray().size()
        && value != m_rateIndex) {
        m_rateIndex = value;
        emit dataChanged();
    }
}

int Backend::debounceMs() const { return m_debounce; }

void Backend::setDebounce(int value)
{
    value = qBound(0, value, 30);
    if (value != m_debounce) {
        m_debounce = value;
        emit dataChanged();
    }
}

int Backend::sleepIndex() const { return m_sleepIndex; }

void Backend::setSleepIndex(int value)
{
    if (value >= 0 && value < m_sleepValues.size() && value != m_sleepIndex) {
        m_sleepIndex = value;
        emit dataChanged();
    }
}

int Backend::lodIndex() const { return m_lodIndex; }

void Backend::setLodIndex(int value)
{
    if (value >= 0 && value < m_state.value("lods").toArray().size()
        && value != m_lodIndex) {
        m_lodIndex = value;
        emit dataChanged();
    }
}

int Backend::profileIndex() const { return m_profileIndex; }

void Backend::setProfileIndex(int value)
{
    if (value >= 0 && value < 3 && value != m_profileIndex) {
        m_profileIndex = value;
        emit dataChanged();
    }
}

int Backend::audioMode() const { return m_audioModeIndex; }

void Backend::setAudioMode(int value)
{
    if (value >= 0 && value < m_audioModes.size() && value != m_audioModeIndex) {
        m_audioModeIndex = value;
        emit dataChanged();
    }
}

int Backend::lightMode() const { return m_lightModeIndex; }

void Backend::setLightMode(int value)
{
    if (value >= 0 && value < m_lightModes.size() && value != m_lightModeIndex) {
        m_lightModeIndex = value;
        emit dataChanged();
    }
}

int Backend::brightness() const { return m_brightness; }

void Backend::setBrightness(int value)
{
    value = qBound(0, value, 100);
    if (value != m_brightness) {
        m_brightness = value;
        emit dataChanged();
    }
}

int Backend::lightSpeed() const { return m_lightSpeed; }

void Backend::setLightSpeed(int value)
{
    value = qBound(0, value, 4);
    if (value != m_lightSpeed) {
        m_lightSpeed = value;
        emit dataChanged();
    }
}

QString Backend::lightColor() const { return m_lightColor; }

void Backend::setLightColor(const QString &value)
{
    if (value != m_lightColor) {
        m_lightColor = value;
        emit dataChanged();
    }
}

int Backend::latencyIndex() const { return m_latencyIndex; }

void Backend::setLatencyIndex(int value)
{
    value = value ? 1 : 0;
    if (value != m_latencyIndex) {
        m_latencyIndex = value;
        emit dataChanged();
    }
}

bool Backend::winKeyLocked() const { return m_winKeyLocked; }

void Backend::setWinKeyLocked(bool value)
{
    if (value != m_winKeyLocked) {
        m_winKeyLocked = value;
        emit dataChanged();
    }
}

bool Backend::macMode() const { return m_macMode; }

void Backend::setMacMode(bool value)
{
    if (value != m_macMode) {
        m_macMode = value;
        emit dataChanged();
    }
}

// ----------------------------------------------------------------- responses

void Backend::setBusy(bool value)
{
    if (value != m_busy) {
        m_busy = value;
        emit busyChanged();
    }
}

void Backend::setMessage(const QString &text)
{
    m_message = text;
    m_error.clear();
    emit messageChanged();
}

void Backend::setError(const QString &text)
{
    m_error = text;
    m_message.clear();
    emit messageChanged();
}

void Backend::applyState(const QJsonObject &data)
{
    m_state = data;
    syncDeviceIndex();
    emit devicesChanged();

    const QJsonArray rates = data.value("rates").toArray();
    const QJsonValue rateHz = data.value("rate_hz");
    int found = -1;
    for (qsizetype index = 0; index < rates.size(); ++index) {
        if (rates.at(index) == rateHz) {
            found = static_cast<int>(index);
            break;
        }
    }
    m_rateIndex = found >= 0 ? found : data.value("rate_index").toInt();

    if (data.value("kind").toString() == "headset") {
        m_audioModes = data.value("audio_modes").toArray();
        const QJsonValue mode = data.value("audio_mode");
        m_audioModeIndex = 0;
        for (qsizetype index = 0; index < m_audioModes.size(); ++index) {
            if (m_audioModes.at(index).toObject().value("id") == mode) {
                m_audioModeIndex = static_cast<int>(index);
                break;
            }
        }
        emit dataChanged();
        return;
    }

    if (data.value("kind").toString() == "keyboard") {
        m_lightModes = data.value("light_modes").toArray();
        const int mode = data.value("light_mode").toInt();
        m_lightModeIndex = 0;
        for (qsizetype index = 0; index < m_lightModes.size(); ++index) {
            if (m_lightModes.at(index).toObject().value("id").toInt() == mode) {
                m_lightModeIndex = static_cast<int>(index);
                break;
            }
        }
        m_brightness = data.value("brightness").toInt();
        m_lightSpeed = data.value("light_speed").toInt();
        m_lightColor = data.value("light_color").toString();
        if (m_lightColor.isEmpty())
            m_lightColor = QStringLiteral("#ffffff");

        m_sleepValues.clear();
        for (const QJsonValue &value : data.value("sleep_options").toArray())
            m_sleepValues.append(value.toInt());
        if (m_sleepValues.isEmpty())
            m_sleepValues = {0, 1, 3, 5, 10, 30, 60};
        const int sleep = data.value("sleep_minutes").toInt();
        m_sleepIndex = m_sleepValues.indexOf(sleep);
        if (m_sleepIndex < 0)
            m_sleepIndex = 0;

        m_latencyIndex = data.value("latency").toString() == "speed" ? 1 : 0;
        m_winKeyLocked = data.value("win_key_locked").toBool();
        m_macMode = data.value("mac_mode").toBool();
        emit dataChanged();
        return;
    }

    m_sleepValues = {0, 1, 3, 5, 10, 30, 60};
    m_dpi.clear();
    for (const QJsonValue &value : data.value("dpi").toArray())
        m_dpi.append(value.toInt());
    while (m_dpi.size() < 6)
        m_dpi.append(0);
    if (m_dpi.size() > 6)
        m_dpi.resize(6);
    m_activeStage = data.value("active_stage").toInt();

    m_debounce = data.value("debounce_ms").toInt();
    const int sleep = data.value("sleep_minutes").toInt();
    m_sleepIndex = m_sleepValues.indexOf(sleep);
    if (m_sleepIndex < 0)
        m_sleepIndex = 0;

    const QJsonValue lodIndex = data.value("lod_index");
    const QJsonArray lods = data.value("lods").toArray();
    m_lodIndex = 0;
    for (qsizetype index = 0; index < lods.size(); ++index) {
        if (lods.at(index).toObject().value("index") == lodIndex) {
            m_lodIndex = static_cast<int>(index);
            break;
        }
    }
    m_profileIndex = data.value("profile").toInt();

    emit dpiChanged();
    emit dataChanged();
}

// ----------------------------------------------------------------- transport

void Backend::loadDevices()
{
    if (m_bin.isEmpty())
        return;

    QProcess process;
    process.start(m_bin, {"devices", "--json"});
    if (!process.waitForStarted(3000) || !process.waitForFinished(5000)) {
        std::fprintf(stderr, "读取设备列表失败: %s\n",
                     qPrintable(process.errorString()));
        return;
    }
    if (process.exitCode() != 0) {
        std::fprintf(stderr, "%s\n", process.readAllStandardError().trimmed().constData());
        return;
    }

    QJsonParseError parseError;
    const QJsonDocument document =
        QJsonDocument::fromJson(process.readAllStandardOutput(), &parseError);
    if (parseError.error != QJsonParseError::NoError || !document.isArray()) {
        std::fprintf(stderr, "设备列表不是 JSON: %s\n",
                     qPrintable(parseError.errorString()));
        return;
    }
    m_devices = QJsonArray();
    for (const QJsonValue &value : document.array()) {
        if (value.isObject())
            m_devices.append(value);
    }
    syncDeviceIndex();
    emit devicesChanged();
}

void Backend::syncDeviceIndex()
{
    if (m_devices.isEmpty()) {
        m_deviceIndex = -1;
        return;
    }

    const QString current = m_state.value("device").toString();
    if (!current.isEmpty()) {
        for (qsizetype index = 0; index < m_devices.size(); ++index) {
            if (m_devices.at(index).toObject().value("path").toString() == current) {
                m_deviceIndex = static_cast<int>(index);
                return;
            }
        }
    }

    QString forced;
    if (m_serverArgs.contains("--keyboard"))
        forced = "keyboard";
    else if (m_serverArgs.contains("--headset"))
        forced = "headset";
    else if (m_serverArgs.contains("--mouse"))
        forced = "mouse";
    if (!forced.isEmpty()) {
        for (qsizetype index = 0; index < m_devices.size(); ++index) {
            if (m_devices.at(index).toObject().value("kind").toString() == forced) {
                m_deviceIndex = static_cast<int>(index);
                return;
            }
        }
    }

    const int deviceArg = m_serverArgs.indexOf("--device");
    if (deviceArg >= 0 && deviceArg + 1 < m_serverArgs.size()) {
        const QString explicitPath = m_serverArgs.at(deviceArg + 1);
        for (qsizetype index = 0; index < m_devices.size(); ++index) {
            if (m_devices.at(index).toObject().value("path").toString() == explicitPath) {
                m_deviceIndex = static_cast<int>(index);
                return;
            }
        }
    }

    m_deviceIndex = 0;
}

void Backend::ensureServer()
{
    if (m_proc->state() != QProcess::NotRunning)
        return;
    if (m_bin.isEmpty()) {
        setError(m_error.isEmpty() ? QStringLiteral("找不到 mchose 可执行文件") : m_error);
        return;
    }
    m_proc->start(m_bin, QStringList{"serve"} + m_serverArgs);
    if (!m_proc->waitForStarted(3000))
        setError(QStringLiteral("无法启动 mchose serve: %1").arg(m_proc->errorString()));
}

void Backend::send(const QString &method, const QJsonObject &params)
{
    if (m_busy)
        return;
    ensureServer();
    if (m_proc->state() == QProcess::NotRunning)
        return;

    QJsonObject request{{"id", ++m_requestId}, {"method", method}};
    for (auto it = params.begin(); it != params.end(); ++it)
        request.insert(it.key(), it.value());

    m_pending = m_requestId;
    setBusy(true);
    m_timeout->start();

    const QByteArray payload = QJsonDocument(request).toJson(QJsonDocument::Compact) + '\n';
    if (m_proc->write(payload) < 0) {
        m_timeout->stop();
        m_pending = -1;
        setBusy(false);
        setError(QStringLiteral("发送请求失败: %1").arg(m_proc->errorString()));
    }
}

void Backend::onStdout()
{
    m_stdoutBuffer += m_proc->readAllStandardOutput();
    qsizetype newline = -1;
    while ((newline = m_stdoutBuffer.indexOf('\n')) >= 0) {
        const QByteArray line = m_stdoutBuffer.left(newline);
        m_stdoutBuffer.remove(0, newline + 1);
        if (!line.trimmed().isEmpty())
            handleResponse(line);
    }
}

void Backend::handleResponse(const QByteArray &line)
{
    QJsonParseError parseError;
    const QJsonDocument document = QJsonDocument::fromJson(line, &parseError);
    if (parseError.error != QJsonParseError::NoError || !document.isObject()) {
        m_timeout->stop();
        m_pending = -1;
        setBusy(false);
        setError(QStringLiteral("RPC 回复不是 JSON: %1\n%2")
                     .arg(parseError.errorString(),
                          QString::fromUtf8(line.left(200))));
        return;
    }

    const QJsonObject response = document.object();
    if (m_pending < 0 || response.value("id").toInt() != m_pending)
        return;

    m_timeout->stop();
    m_pending = -1;
    setBusy(false);

    if (!response.value("ok").toBool()) {
        setError(response.value("error").toString(QStringLiteral("未知 RPC 错误")));
        return;
    }

    const QJsonValue state = response.value("state");
    if (state.isObject())
        applyState(state.toObject());

    const QString message = response.value("message").toString();
    setMessage(message.isEmpty() ? QStringLiteral("完成") : message);
}

void Backend::onStderr()
{
    const QByteArray data = m_proc->readAllStandardError().trimmed();
    if (!data.isEmpty())
        std::fprintf(stderr, "%s\n", data.constData());
}

void Backend::onTimeout()
{
    if (m_pending < 0)
        return;
    m_timedOut = true;
    m_pending = -1;
    setBusy(false);
    setError(QStringLiteral("mchose serve 超时，已停止服务；下次请求会重启"));
    m_proc->kill();
    m_proc->waitForFinished(1000);
}

void Backend::onFinished(int exitCode)
{
    m_timeout->stop();
    m_pending = -1;
    m_stdoutBuffer.clear();
    setBusy(false);
    if (m_timedOut) {
        m_timedOut = false;
        return;
    }
    if (exitCode != 0)
        setError(QStringLiteral("mchose serve 已退出（退出码 %1）").arg(exitCode));
    else
        setError(QStringLiteral("mchose serve 已退出"));
}

void Backend::onProcessError()
{
    m_timeout->stop();
    m_pending = -1;
    m_stdoutBuffer.clear();
    setBusy(false);
    setError(QStringLiteral("mchose serve 无法启动: %1").arg(m_proc->errorString()));
}

void Backend::shutdown()
{
    m_timeout->stop();
    if (m_proc->state() == QProcess::NotRunning)
        return;
    m_proc->closeWriteChannel();
    if (!m_proc->waitForFinished(5000)) {
        m_proc->terminate();
        if (!m_proc->waitForFinished(1000)) {
            m_proc->kill();
            m_proc->waitForFinished(1000);
        }
    }
}

// ------------------------------------------------------------------ commands

void Backend::refresh()
{
    loadDevices();
    const QString current = m_state.value("device").toString();
    QStringList paths;
    for (const QJsonValue &value : m_devices)
        paths.append(value.toObject().value("path").toString());
    if (!current.isEmpty() && !paths.contains(current) && !m_devices.isEmpty())
        selectDevice(m_deviceIndex);
    else
        send("status");
}

void Backend::selectDevice(int index)
{
    if (index < 0 || index >= m_devices.size())
        return;
    const QString path = m_devices.at(index).toObject().value("path").toString();
    if (path.isEmpty())
        return;

    m_deviceIndex = index;
    m_serverArgs = {"--device", path};
    m_state = {};
    emit devicesChanged();
    emit dataChanged();
    send("selectDevice", {{"path", path}});
}

void Backend::applyDpi(const QVariantList &values)
{
    if (values.size() != 6) {
        setError(QStringLiteral("需要六个 DPI 值"));
        return;
    }
    QJsonArray dpi;
    for (const QVariant &value : values)
        dpi.append(value.toInt());
    send("setDpi", {{"values", dpi}});
}

void Backend::applyStage()
{
    send("setStage", {{"stage", m_activeStage}});
}

void Backend::applyRate()
{
    const QJsonArray rates = m_state.value("rates").toArray();
    if (rates.isEmpty()) {
        setError(QStringLiteral("还没有读到设备"));
        return;
    }
    send("setRate", {{"hz", rates.at(m_rateIndex)}});
}

void Backend::applyDebounce()
{
    send("setDebounce", {{"ms", m_debounce}});
}

void Backend::applySleep()
{
    send("setSleep", {{"minutes", m_sleepValues.value(m_sleepIndex)}});
}

void Backend::applyLod()
{
    const QJsonArray lods = m_state.value("lods").toArray();
    if (lods.isEmpty()) {
        setError(QStringLiteral("还没有读到设备"));
        return;
    }
    const QJsonObject lod = lods.at(m_lodIndex).toObject();
    send("setLod", {{"mm", lod.value("mm").toDouble(1)}});
}

void Backend::applyProfile()
{
    send("setProfile", {{"profile", m_profileIndex}});
}

void Backend::applyLight()
{
    if (m_lightModes.isEmpty()) {
        setError(QStringLiteral("还没有读到键盘"));
        return;
    }
    const int mode = m_lightModes.at(m_lightModeIndex).toObject().value("id").toInt();
    send("setLight",
          {{"mode", mode},
           {"brightness", m_brightness},
           {"speed", m_lightSpeed},
           {"color", m_lightColor}});
}

void Backend::applyAudioMode()
{
    if (m_audioModes.isEmpty()) {
        setError(QStringLiteral("还没有读到耳机"));
        return;
    }
    const QString mode = m_audioModes.at(m_audioModeIndex).toObject().value("id").toString();
    send("setAudioMode", {{"mode", mode}});
}

void Backend::applyPerformance()
{
    const QJsonArray rates = m_state.value("rates").toArray();
    if (rates.isEmpty()) {
        setError(QStringLiteral("还没有读到键盘"));
        return;
    }
    send("setPerformance",
          {{"rate_hz", rates.at(m_rateIndex)},
           {"sleep_minutes", m_sleepValues.value(m_sleepIndex)},
           {"latency", m_latencyIndex ? QStringLiteral("speed") : QStringLiteral("standard")},
           {"win_key_locked", m_winKeyLocked},
           {"mac_mode", m_macMode}});
}

void Backend::backup()
{
    if (isHeadset()) {
        setError(QStringLiteral("耳机没有可备份的配置块"));
        return;
    }
    QString base = qEnvironmentVariable("XDG_STATE_HOME");
    if (base.isEmpty())
        base = QDir::homePath() + "/.local/state";
    const QString suffix = isKeyboard() ? QStringLiteral("json") : QStringLiteral("bin");
    const QString path =
        QStringLiteral("%1/mchose/gui-backup-%2.%3")
            .arg(base)
            .arg(QDateTime::currentSecsSinceEpoch())
            .arg(suffix);
    QDir().mkpath(base + "/mchose");
    send("backup", {{"path", path}});
}
