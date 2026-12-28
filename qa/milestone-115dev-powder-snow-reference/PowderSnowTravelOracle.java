import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.entity.*;import net.minecraft.world.entity.ai.attributes.Attributes;import net.minecraft.world.item.*;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.*;import net.minecraft.core.registries.*;import com.mojang.authlib.GameProfile;import java.nio.file.*;import java.util.*;import java.io.*;
public class PowderSnowTravelOracle{
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var ac=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("powder-snow-travel");var s=GameTestServer.create(Thread.currentThread(),ac,ServerPacksSource.createPackRepository(ac),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(s);var w=s.overworld();var p=new ServerPlayer(s,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var snow=Blocks.POWDER_SNOW.defaultBlockState();var f=Entity.class.getDeclaredField("stuckSpeedMultiplier");f.setAccessible(true);var mod=LivingEntity.class.getDeclaredMethod("updateFrozenEffectMovementSpeedPenalty");mod.setAccessible(true);
  try(var out=new PrintWriter(a[1])){
  for(int k=0;k<3;k++){
   for(int x=-3;x<=3;x++)for(int z=-4;z<=10;z++)for(int y=100;y<108;y++){var b=y==100?Blocks.STONE.defaultBlockState():y<=102&&z>=2&&z<=8?snow:Blocks.AIR.defaultBlockState();var q=new BlockPos(x,y,z);w.getChunk(x>>4,z>>4).setBlockState(q,b,Block.UPDATE_SKIP_ON_PLACE);}
   p.setPose(Pose.STANDING);p.setTicksFrozen(0);p.setIsInPowderSnow(false);f.set(p,Vec3.ZERO);p.fallDistance=0.;p.setPos(.5,k==0?101.:107.,k==0?.5:3.5);p.setOnGround(k==0);p.setYRot(0);p.setXRot(0);p.setSprinting(false);p.setDeltaMovement(new Vec3(0.,-0.08*(double)0.98f,0.));p.setItemSlot(EquipmentSlot.FEET,k==2?new ItemStack(Items.LEATHER_BOOTS):ItemStack.EMPTY);mod.invoke(p);
   out.printf("S\t%d\t%.17g\t%.17g\t%.17g%n",k,p.getX(),p.getY(),p.getZ());
   for(int i=0;i<100;i++){
    var before=p.position();p.setIsInPowderSnow(false);p.setShiftKeyDown(false);p.setSpeed((float)p.getAttributeValue(Attributes.MOVEMENT_SPEED));p.travel(new Vec3(0.,0.,k==0&&i<70?0.98f:0.));p.applyEffectsFromBlocks(before,p.position());if(!p.isInPowderSnow||!p.canFreeze())p.setTicksFrozen(Math.max(0,p.getTicksFrozen()-2));mod.invoke(p);var v=p.getDeltaMovement();var mul=(Vec3)f.get(p);
    out.printf("T\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b\t%d\t%b\t%.17g\t%.17g\t%.17g\t%.17g%n",i,p.getX(),p.getY(),p.getZ(),v.x,v.y,v.z,p.onGround(),p.getTicksFrozen(),p.isInPowderSnow,p.fallDistance,mul.x,mul.y,mul.z);
   }
  }}System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}
 }
}
