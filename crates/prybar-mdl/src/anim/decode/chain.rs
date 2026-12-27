use crate::read::offset;
use crate::Result;
use prybar_io::Reader;

/// Maps each bone to its `mstudioanim_t` record; bones absent from the
/// chain keep their default pose. The engine walks bones and records side
/// by side, so a record whose bone does not come after the one before it
/// ends the chain. That also ends forged loops at once, which matters
/// because a one-frame section makes every frame walk its own chain.
pub fn records(r: &Reader, start: usize, bones: usize) -> Result<Vec<Option<usize>>> {
    let mut out = vec![None; bones];
    let (mut at, mut first_free) = (start, 0);
    loop {
        let bone = usize::from(r.read::<u8>(at)?);
        let next: i16 = r.read(at + 2)?;
        if bone < first_free || bone >= bones {
            break;
        }
        out[bone] = Some(at);
        first_free = bone + 1;
        if next == 0 {
            break;
        }
        at = offset(at, next.into())?;
    }
    Ok(out)
}
