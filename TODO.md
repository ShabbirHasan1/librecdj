# ToDo

## Done 
- [x] Ramping
- [x] Cueing
- [x] Nudging
- [x] Quantized beat jump
- [x] BPM Sync on load
- [x] beat & bar counter
- [x] Bug: Beat counter goes up to 5?
- [x] Bug: Main bpm takes paused tracks into account
- [x] Quit dialog
- [x] Looping 
- [x] Set first beat pos (maybe just use the cue_pos?)
- [x] Shift + loop set loop end to current position
- [x] Overview waveforms
- [x] render waveform
  - [x] Arc<> the buffer
- [x] 3band waveforms
  - [x] waveform zoom
  - [x] +/= button to zoom into waveform
- [x] deck cloning

## Bugs
- [ ] loop sizes are sometimes wrong? Saw 15 & 7. Maybe this happens when changing the tempo?
- [ ] Cranking up pitch enormously causes panic at some point:
      > panicked at 'range end index 4054 out of range for slice of length 4048', libplayer/src/utils.rs:39:9
      > fatal runtime error: failed to initiate panic, error 5
      > Abgebrochen (Speicherabzug geschrieben)
- [x] sometimes on load file audio cracks. Maybe because of freeing the Arc in the audio engine thread?
- [x] Loading .aiff causes panic:
      > panicked at 'unsupported format: IoError(Custom { kind: UnexpectedEof, error: "end of stream" })', libplayer/src/sample_loader.rs:145:10
- [x] Loading .m3u causes panic


## Next
- [ ] tag: stars
- [ ] remove track from playlist`
- [ ] Save cue pos to file
- [ ] track color
- [x] change tempo of all decks


## Low priority
- [ ] search library
- [ ] quantized jump to position
- [ ] clicking on loading file
- [ ] Escape for ejecting a track?
- [ ] use ratatui over tui
- [ ] async load metadata
- [ ] window on top of library view??


## Ideas
- [ ] +/= button to zoom into waveform
- [ ] Use yt-dlp to get track files for tests
- [ ] Reverse Controls
- [ ] Slip
- [ ] Spin Back/Forward
- [ ] State recovery
  - Save periodically:
    - selected folder
    - loaded files
    - positions
    - etc
  - On startup recover
  - This could help to recover from panics/failures?
