import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.level.GameType;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.world.phys.*;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class CactusPlayerOracle{
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-cactus-player-contact");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,111,8);
 try(var out=new PrintWriter(a[0])){for(var block:List.of(Blocks.CACTUS.defaultBlockState(),Blocks.CACTUS_FLOWER.defaultBlockState())){
   int id=Block.BLOCK_STATE_REGISTRY.getId(block);w.setBlock(p,block,2|16|32);
   for(GameType mode:List.of(GameType.SURVIVAL,GameType.CREATIVE)){
    Player player=new Player(w,new GameProfile(new UUID(0,42),"test-cactus-player")){
      @Override public GameType gameMode(){return mode;}
      @Override public boolean isClientAuthoritative(){return false;}
    };
    mode.updatePlayerAbilities(player.getAbilities());player.setNoGravity(true);player.getAttribute(net.minecraft.world.entity.ai.attributes.Attributes.ARMOR).setBaseValue(0);player.setHealth(20);player.setPos(8.5,111.5,8.5);
    for(int tick=0;tick<=42;tick++){out.printf(Locale.ROOT,"P\t%d\t%s\t%d\t%.9f\t%d%n",id,mode,tick,player.getHealth(),player.getInvulnerableTime());player.tick();player.setPos(8.5,111.5,8.5);block.entityInside(w,p,player,InsideBlockEffectApplier.NOOP,false);}
   }
 }}System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
