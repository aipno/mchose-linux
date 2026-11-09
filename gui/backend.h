#pragma once

#include <QJsonArray>
#include <QJsonObject>
#include <QObject>
#include <QStringList>
#include <QVector>

class QProcess;
class QTimer;

class Backend : public QObject {
    Q_OBJECT

    Q_PROPERTY(bool deviceAvailable READ deviceAvailable NOTIFY dataChanged)
    Q_PROPERTY(QString name READ name NOTIFY dataChanged)
    Q_PROPERTY(QString firmware READ firmware NOTIFY dataChanged)
    Q_PROPERTY(QString connection READ connection NOTIFY dataChanged)
    Q_PROPERTY(QString devicePath READ devicePath NOTIFY dataChanged)
    Q_PROPERTY(QStringList deviceOptions READ deviceOptions NOTIFY devicesChanged)
    Q_PROPERTY(int deviceIndex READ deviceIndex NOTIFY devicesChanged)
    Q_PROPERTY(int battery READ battery NOTIFY dataChanged)
    Q_PROPERTY(bool charging READ charging NOTIFY dataChanged)
    Q_PROPERTY(QString chargeStatus READ chargeStatus NOTIFY dataChanged)
    Q_PROPERTY(bool connected READ connected NOTIFY dataChanged)
    Q_PROPERTY(QVariantList dpiValues READ dpiValues NOTIFY dpiChanged)
    Q_PROPERTY(int dpiMax READ dpiMax NOTIFY dataChanged)
    Q_PROPERTY(int enabledStages READ enabledStages NOTIFY dataChanged)
    Q_PROPERTY(QStringList rateOptions READ rateOptions NOTIFY dataChanged)
    Q_PROPERTY(QStringList sleepOptions READ sleepOptions NOTIFY dataChanged)
    Q_PROPERTY(QStringList lodOptions READ lodOptions NOTIFY dataChanged)
    Q_PROPERTY(QStringList profileOptions READ profileOptions NOTIFY dataChanged)

    Q_PROPERTY(int activeStage READ activeStage WRITE setActiveStage NOTIFY dataChanged)
    Q_PROPERTY(int rateIndex READ rateIndex WRITE setRateIndex NOTIFY dataChanged)
    Q_PROPERTY(int debounceMs READ debounceMs WRITE setDebounce NOTIFY dataChanged)
    Q_PROPERTY(int sleepIndex READ sleepIndex WRITE setSleepIndex NOTIFY dataChanged)
    Q_PROPERTY(int lodIndex READ lodIndex WRITE setLodIndex NOTIFY dataChanged)
    Q_PROPERTY(int profileIndex READ profileIndex WRITE setProfileIndex NOTIFY dataChanged)

    Q_PROPERTY(bool isKeyboard READ isKeyboard NOTIFY dataChanged)
    Q_PROPERTY(bool isHeadset READ isHeadset NOTIFY dataChanged)
    Q_PROPERTY(QStringList audioOptions READ audioOptions NOTIFY dataChanged)
    Q_PROPERTY(int audioMode READ audioMode WRITE setAudioMode NOTIFY dataChanged)
    Q_PROPERTY(QStringList lightOptions READ lightOptions NOTIFY dataChanged)
    Q_PROPERTY(int lightMode READ lightMode WRITE setLightMode NOTIFY dataChanged)
    Q_PROPERTY(int brightness READ brightness WRITE setBrightness NOTIFY dataChanged)
    Q_PROPERTY(int lightSpeed READ lightSpeed WRITE setLightSpeed NOTIFY dataChanged)
    Q_PROPERTY(QString lightColor READ lightColor WRITE setLightColor NOTIFY dataChanged)
    Q_PROPERTY(QStringList latencyOptions READ latencyOptions NOTIFY dataChanged)
    Q_PROPERTY(int latencyIndex READ latencyIndex WRITE setLatencyIndex NOTIFY dataChanged)
    Q_PROPERTY(bool winKeyLocked READ winKeyLocked WRITE setWinKeyLocked NOTIFY dataChanged)
    Q_PROPERTY(bool macMode READ macMode WRITE setMacMode NOTIFY dataChanged)

    Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
    Q_PROPERTY(QString statusMessage READ statusMessage NOTIFY messageChanged)
    Q_PROPERTY(QString errorMessage READ errorMessage NOTIFY messageChanged)

public:
    explicit Backend(QObject *parent = nullptr);
    ~Backend() override;

    void shutdown();

    Q_INVOKABLE void refresh();
    Q_INVOKABLE void selectDevice(int index);
    Q_INVOKABLE void applyDpi(const QVariantList &values);
    Q_INVOKABLE void applyStage();
    Q_INVOKABLE void applyRate();
    Q_INVOKABLE void applyDebounce();
    Q_INVOKABLE void applySleep();
    Q_INVOKABLE void applyLod();
    Q_INVOKABLE void applyProfile();
    Q_INVOKABLE void applyLight();
    Q_INVOKABLE void applyAudioMode();
    Q_INVOKABLE void applyPerformance();
    Q_INVOKABLE void backup();

    bool deviceAvailable() const;
    QString name() const;
    QString firmware() const;
    QString connection() const;
    QString devicePath() const;
    QStringList deviceOptions() const;
    int deviceIndex() const;
    int battery() const;
    bool charging() const;
    QString chargeStatus() const;
    bool connected() const;
    QVariantList dpiValues() const;
    int dpiMax() const;
    int enabledStages() const;
    QStringList rateOptions() const;
    QStringList sleepOptions() const;
    QStringList lodOptions() const;
    QStringList profileOptions() const;

    int activeStage() const;
    void setActiveStage(int value);
    int rateIndex() const;
    void setRateIndex(int value);
    int debounceMs() const;
    void setDebounce(int value);
    int sleepIndex() const;
    void setSleepIndex(int value);
    int lodIndex() const;
    void setLodIndex(int value);
    int profileIndex() const;
    void setProfileIndex(int value);

    bool isKeyboard() const;
    bool isHeadset() const;
    QStringList audioOptions() const;
    int audioMode() const;
    void setAudioMode(int value);
    QStringList lightOptions() const;
    int lightMode() const;
    void setLightMode(int value);
    int brightness() const;
    void setBrightness(int value);
    int lightSpeed() const;
    void setLightSpeed(int value);
    QString lightColor() const;
    void setLightColor(const QString &value);
    QStringList latencyOptions() const;
    int latencyIndex() const;
    void setLatencyIndex(int value);
    bool winKeyLocked() const;
    void setWinKeyLocked(bool value);
    bool macMode() const;
    void setMacMode(bool value);

    bool busy() const;
    QString statusMessage() const;
    QString errorMessage() const;

signals:
    void dataChanged();
    void devicesChanged();
    void dpiChanged();
    void busyChanged();
    void messageChanged();

private:
    void loadDevices();
    void syncDeviceIndex();
    void ensureServer();
    void send(const QString &method, const QJsonObject &params = {});
    void handleResponse(const QByteArray &line);
    void applyState(const QJsonObject &data);
    void setBusy(bool value);
    void setMessage(const QString &text);
    void setError(const QString &text);
    void onStdout();
    void onStderr();
    void onFinished(int exitCode);
    void onProcessError();
    void onTimeout();

    QString m_bin;
    QStringList m_serverArgs;
    QProcess *m_proc;
    QTimer *m_timeout;
    bool m_timedOut = false;

    QByteArray m_stdoutBuffer;
    int m_requestId = 0;
    int m_pending = -1;
    bool m_busy = false;
    QString m_message;
    QString m_error;
    QJsonObject m_state;
    QJsonArray m_devices;
    int m_deviceIndex = -1;
    QVector<int> m_dpi{400, 800, 1600, 3200, 6400, 42000};
    int m_activeStage = 0;
    int m_rateIndex = 0;
    int m_debounce = 8;
    int m_sleepIndex = 0;
    int m_lodIndex = 0;
    int m_profileIndex = 0;
    QVector<int> m_sleepValues{0, 1, 3, 5, 10, 30, 60};
    QJsonArray m_lightModes;
    int m_lightModeIndex = 0;
    int m_brightness = 100;
    int m_lightSpeed = 0;
    QString m_lightColor = "#ffffff";
    int m_latencyIndex = 0;
    bool m_winKeyLocked = false;
    bool m_macMode = false;
    QJsonArray m_audioModes;
    int m_audioModeIndex = 0;
};
