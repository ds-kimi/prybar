-- Plays the sequence and holds both attacks until it is over.
local function play(weapon)
    local owner = weapon:GetOwner()
    if not IsValid(owner) or not owner:IsPlayer() then return end
    local view = owner:GetViewModel()
    local id = view:LookupSequence("{SEQUENCE}")
    if id < 0 then return end
    view:SendViewModelMatchingSequence(id)
    local over = CurTime() + view:SequenceDuration(id)
    weapon:SetNextPrimaryFire(over)
    weapon:SetNextSecondaryFire(over)
end
