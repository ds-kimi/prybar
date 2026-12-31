-- Ammunition comes back when the animation ends, so the reload takes as long
-- as the sequence. Of several sequences with {ACT} one is picked at random.
function SWEP:Reload()
    self:DefaultReload({ACT})
end
