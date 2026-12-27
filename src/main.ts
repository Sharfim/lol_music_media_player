import { invoke, convertFileSrc } from "@tauri-apps/api/core";

async function playFile(path: string) {
    try {
        await invoke('play_track', { path: path });
    } catch (e) {
        console.error("Ошибка воспроизведения:", e);
    }
}

// Пауза
async function pause() {
    await invoke('pause_track');
}

// Продолжить
async function resume() {
    await invoke('resume_track');
}

// Стоп
async function stop() {
    await invoke('stop_track');
}

// Громкость (от 0.0 до 1.0)
async function setVol(vol: number) {
    await invoke('set_volume', { volume: vol });
}

let t: boolean = false;

let music_player = document.getElementById('music_player');
//let music_player.style.display = 'none';
let play_bth = document.getElementById('play-btn');
let music_player_img = document.getElementById('music_player_img') as HTMLImageElement;
let volume = 1.0;

document.getElementById('play-btn')?.addEventListener('click', () => {
    if (!t) {
        play_bth.textContent = "✋";
        resume();
        t = true;
    }
    else {
        play_bth.textContent = "▶️";
        pause();
        t = false;
    }
});

document.getElementById('increase_volume')?.addEventListener('click', () => {
    volume += 0.05;
    if (volume > 1) volume = 1;
    setVol(volume);
    console.log(volume);
});
document.getElementById('lower_volume')?.addEventListener('click', () => {
    volume -= 0.05;
    if (volume < 0) volume = 0;
    setVol(volume);
})

document.getElementById('bth_m_2')?.addEventListener('click', () => {
    music_player.style.display = 'block';
    stop();
    playFile('/home/sharfim/Downloads/l.mp3');
    console.log("lol");
    t = true;
    play_bth.textContent = "✋";
});

document.getElementById('bth_m_1')?.addEventListener('click', () => {
    music_player.style.display = 'block';
    stop();
    playFile('/home/sharfim/Downloads/u.aac');
    console.log("lol");
    t = true;
    play_bth.textContent = "✋";
    music_player_img.src = convertFileSrc('/home/sharfim/Downloads/l.jpg');
});