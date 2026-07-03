# rasn-xer-choice-repro

Minimal standalone reproduction of an XER labeling bug in `rasn` (0.28.13):
- `SEQUENCE OF CHOICE` emits the wrong element name in XER.
- Expected CHOICE item tag: `uM270`
- Actual emitted tag: `constrainedData`

## Run

```bash
cargo run
```

## Current output (actual)

```xml
<Msg><messageData><elementIds><constrainedData><clearanceType><approach /></clearanceType><assignedTime /></constrainedData></elementIds></messageData></Msg>
```

## Expected output

```xml
<Msg><messageData><elementIds><uM270><clearanceType><approach /></clearanceType><assignedTime /></uM270></elementIds></messageData></Msg>
```
