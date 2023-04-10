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

## Bugs
- [ ] loop sizes are sometimes wrong? Saw 15 & 7. Maybe this happens when changing the tempo?

## Next
- [ ] Save cue pos to file
  - [ ] write_metadata method
- [ ] change tempo of all decks
- [ ] better library
  - [ ] async load metadata
  - [ ] window on top of library view
- [ ] deck cloning
- [ ] use ratatui over tui


## Low priority
- [ ] clicking on loading file
- [ ] Escape for ejecting a track?


## Ideas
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
