-- Takes one round, shoots nothing: add your bullet or your trace here.
function SWEP:PrimaryAttack()
    if not self:CanPrimaryAttack() then return end
    play(self)
    self:TakePrimaryAmmo(1)
end
