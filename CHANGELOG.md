# CHANGELOG

## Unreleased
### librecdj
- Add conversion of openkey & traditional key notations to lancelot notation
- Transpose key notation according to deck bpm or in library view according to main bpm
- Change keybindings for yxcv to change tempo of all decks, and win+x,y,c,v to change tempo for selected deck 

### libkeynotation
- initial release
- fix panic because of overseen todo!
- implement transposing by factor/bpm

### libmetadata
- initial release
- use lofty for tag reading
- add support for flac, wav, aiff...

### libplayer
- Fix bug in resampler where pitch couldnt get changed if `sample_rate_in` == `sample_rate_out`
- Update rubato to 0.14.1
- Switch to git version of symphonia at commit b157bb5
- Add support for flac/wav/aiff

