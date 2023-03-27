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

## Next
- [ ] Looping 
- [ ] Save cue pos to file
- [x] Set first beat pos (maybe just use the cue_pos?)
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
