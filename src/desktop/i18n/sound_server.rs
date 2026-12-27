//! The Linux microphone note shown when ALSA's default device goes to a
//! sound card directly instead of the sound server (#3970).
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

const NOTE: &str = "Hex EU+ is recording from another sound card, not this microphone. Install pipewire-alsa, then restart Hex EU+.";

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    (NOTE, [
        "Hex EU+ nagrywa z innej karty dźwiękowej, a nie z tego mikrofonu. Zainstaluj pipewire-alsa, a potem uruchom Hex EU+ ponownie.",
        "Hex EU+ 正在从另一块声卡录音，而不是这个麦克风。请安装 pipewire-alsa，然后重新启动 Hex EU+。",
        "Hex EU+ はこのマイクではなく、別のサウンドカードから録音しています。pipewire-alsa をインストールしてから Hex EU+ を再起動してください。",
        "Hex EU+ nimmt von einer anderen Soundkarte auf, nicht von diesem Mikrofon. Installiere pipewire-alsa und starte Hex EU+ dann neu.",
        "Hex EU+ está grabando desde otra tarjeta de sonido, no desde este micrófono. Instala pipewire-alsa y luego reinicia Hex EU+.",
        "Hex EU+ записує з іншої звукової карти, а не з цього мікрофона. Установіть pipewire-alsa, а потім перезапустіть Hex EU+.",
    ]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[(
    NOTE,
    "Hex EU+ enregistre depuis une autre carte son, pas depuis ce micro. Installez pipewire-alsa, puis redémarrez Hex EU+.",
)];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[(
    NOTE,
    "O Hex EU+ está gravando de outra placa de som, não deste microfone. Instale o pipewire-alsa e reinicie o Hex EU+.",
)];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[(
    NOTE,
    "Hex EU+ записывает с другой звуковой карты, а не с этого микрофона. Установите pipewire-alsa и перезапустите Hex EU+.",
)];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[(
    NOTE,
    "A Hex EU+ egy másik hangkártyáról rögzít, nem erről a mikrofonról. Telepítsd a pipewire-alsa csomagot, majd indítsd újra a Hex EU+-t.",
)];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[(
    NOTE,
    "Hex EU+ bu mikrofondan değil, başka bir ses kartından kaydediyor. pipewire-alsa paketini kurun, ardından Hex EU+'yı yeniden başlatın.",
)];
