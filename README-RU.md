# RemontyashConnect

[English](README.md) · **Русский**

Открытый Windows-клиент для VPN/TUN, системного прокси, гибкой маршрутизации и обхода DPI (**Zapret 2.0 Flowseal**) на базе **Rust + egui** с интерфейсом **Liquid Acrylic** (матовое стекло) и адаптивным **GLSL Noise Gradient**.

> **Авторство и лицензия**: RemontyashConnect является форком / производной работой на базе [krambovic/Lumen](https://github.com/krambovic/Lumen) и распространяется под лицензией **GNU General Public License v3.0** ([LICENSE](LICENSE), [NOTICE.md](NOTICE.md)).

## Основные возможности

- **Движки**: `sing-box` + `Xray-core` (TUN, Системный прокси, Локальный прокси) и встроенный **Zapret 2.0 Flowseal** с автоматической проверкой обхода.
- **Интерфейс Liquid Acrylic**: карточки с эффектом матового стекла, фоновый GLSL-шейдер (концентрические волны + 1:1 плёночное зерно, 120 FPS+), 7 пресетов градиента и адаптивная светлая/тёмная тема.
- **Живая телеметрия**: скорость загрузки/выгрузки, статистика сессии, эквалайзер задержки и трафик по приложениям.
- **Оффлайн-совместимость**: локальный VC++ Runtime и автоматический фоллбэк на Mesa3D (`llvmpipe`) при отсутствии GPU-драйверов.

## Сборка из исходников (Windows x64)

```powershell
cd windows
python build.py --no-zip
```

Готовый установщик создаётся в `rust/dist/RemontyashConnect-Setup-windows-x64.exe`.
