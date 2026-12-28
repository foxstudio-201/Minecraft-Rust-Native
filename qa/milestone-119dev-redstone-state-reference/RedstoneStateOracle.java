import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.Level;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import com.mojang.authlib.GameProfile;import net.minecraft.world.entity.player.Player;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.BlockHitResult;import net.minecraft.world.phys.Vec3;import java.nio.file.*;import java.util.*;import java.io.*;
public class RedstoneStateOracle {
 static void report(PrintWriter out,String op,BlockState s){out.printf("%s\t%b\t%d\t%b%n",op,s.getValue(RedStoneOreBlock.LIT),s.getLightEmission(),s.isRandomlyTicking());}
 public static void main(String[] a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("ore");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var pos=new BlockPos(4,101,4);
 var attack=RedStoneOreBlock.class.getDeclaredMethod("attack",BlockState.class,Level.class,BlockPos.class,Player.class);attack.setAccessible(true);
 var random=RedStoneOreBlock.class.getDeclaredMethod("randomTick",BlockState.class,ServerLevel.class,BlockPos.class,RandomSource.class);random.setAccessible(true);
 var use=RedStoneOreBlock.class.getDeclaredMethod("useItemOn",ItemStack.class,BlockState.class,Level.class,BlockPos.class,Player.class,InteractionHand.class,BlockHitResult.class);use.setAccessible(true);
 try(var out=new PrintWriter(a[1])){int id=149;
 for(var b:new Block[]{Blocks.REDSTONE_ORE,Blocks.DEEPSLATE_REDSTONE_ORE}){
 var st=b.defaultBlockState();
 out.printf("B\t%d%n",id++);
 w.setBlockAndUpdate(pos,st);report(out,"default",w.getBlockState(pos));
 random.invoke(b,w.getBlockState(pos),w,pos,RandomSource.create(0));report(out,"random_unlit",w.getBlockState(pos));
 attack.invoke(b,w.getBlockState(pos),w,pos,p);report(out,"attack",w.getBlockState(pos));
 random.invoke(b,w.getBlockState(pos),w,pos,RandomSource.create(0));report(out,"random_lit",w.getBlockState(pos));
 p.setShiftKeyDown(true);b.stepOn(w,pos,w.getBlockState(pos),p);report(out,"sneak_step",w.getBlockState(pos));p.setShiftKeyDown(false);
 b.stepOn(w,pos,w.getBlockState(pos),p);report(out,"step",w.getBlockState(pos));
 w.setBlockAndUpdate(pos,st);
 use.invoke(b,new ItemStack(Items.STICK),w.getBlockState(pos),w,pos,p,InteractionHand.MAIN_HAND,new BlockHitResult(Vec3.atCenterOf(pos),Direction.UP,pos,false));
 report(out,"use_stick",w.getBlockState(pos));
 }}
 System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}
