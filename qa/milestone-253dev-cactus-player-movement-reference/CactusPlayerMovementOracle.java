import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.level.GameType;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.world.phys.*;import net.minecraft.util.ProblemReporter;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class CactusPlayerMovementOracle{
 static Player player(ServerLevel w,GameType mode){
  Player p=new Player(w,new GameProfile(new UUID(0,42),"test-cactus-player")){
   @Override public GameType gameMode(){return mode;}
   @Override public boolean isClientAuthoritative(){return false;}
  };
  mode.updatePlayerAbilities(p.getAbilities());p.setNoGravity(true);p.getAttribute(net.minecraft.world.entity.ai.attributes.Attributes.ARMOR).setBaseValue(0);p.setHealth(20);return p;
 }
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-cactus-player-movement");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,111,8);
 var exhaustion=net.minecraft.world.food.FoodData.class.getDeclaredField("exhaustionLevel");exhaustion.setAccessible(true);
 var apply=Entity.class.getDeclaredMethod("applyEffectsFromBlocks");apply.setAccessible(true);
 try(var out=new PrintWriter(a[0])){
 for(int x=5;x<=11;x++)for(int z=5;z<=11;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2|16|32);for(int y=111;y<=114;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2|16|32);}
 for(var block:List.of(Blocks.CACTUS.defaultBlockState(),Blocks.CACTUS_FLOWER.defaultBlockState())){
  int id=Block.BLOCK_STATE_REGISTRY.getId(block);w.setBlock(p,block,2|16|32);
  for(GameType mode:List.of(GameType.SURVIVAL,GameType.CREATIVE))for(int scene=0;scene<3;scene++){
   Player v=player(w,mode);double z=scene==0?8.5:scene==1?7.65:7.72;v.setPos(7.10,111,z);
   for(int tick=0;tick<=30;tick++){out.printf(Locale.ROOT,"M\t%d\t%s\t%d\t%d\t%.12f\t%.12f\t%.12f\t%.9f\t%d\t%d\t%.9f\t%b%n",id,mode,scene,tick,v.getX(),v.getY(),v.getZ(),v.getHealth(),v.damageCooldownTime,v.hurtTime,exhaustion.getFloat(v.getFoodData()),v.horizontalCollision);if(tick==30)break;v.tick();v.move(MoverType.SELF,new Vec3(.12,0,0));apply.invoke(v);}
  }
  for(int reopen=0;reopen<2;reopen++){
   Player v=player(w,GameType.SURVIVAL);v.setPos(7.7625,111,8.5);
   for(int tick=0;tick<=22;tick++){
    if(reopen==1&&tick==5){var outTag=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());v.saveWithoutId(outTag);var tag=outTag.buildResult();v=player(w,GameType.SURVIVAL);v.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));v.setNoGravity(true);}
    out.printf(Locale.ROOT,"R\t%d\t%d\t%d\t%.9f\t%d\t%d\t%.9f%n",id,reopen,tick,v.getHealth(),v.damageCooldownTime,v.hurtTime,exhaustion.getFloat(v.getFoodData()));if(tick==22)break;v.tick();v.setPos(7.7625,111,8.5);block.entityInside(w,p,v,InsideBlockEffectApplier.NOOP,false);
   }
  }
 }
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
