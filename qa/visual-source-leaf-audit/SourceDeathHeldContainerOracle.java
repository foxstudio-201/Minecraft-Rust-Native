import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.Entity;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.inventory.*;import net.minecraft.world.item.*;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceDeathHeldContainerOracle {
 static class Sink extends ServerGamePacketListenerImpl{
  int packets, marked;
  Sink(){super(null,null,null,null);}
  @Override public void send(Packet<?> p){packets++;}
  @Override public void send(Packet<?> p,ChannelFutureListener f){packets++;}
  @Override public void markClientUnloadedAfterDeath(){marked++;}
 }
 record Drop(ItemEntity item,boolean scatter,boolean thrower){}
 static class Probe extends ServerPlayer {
  final ArrayList<Drop> drops=new ArrayList<>(); Probe(GameTestServer s,ServerLevel w,int id){super(s,w,new GameProfile(UUID.nameUUIDFromBytes(("death-held-"+id).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"Fixture"),ClientInformation.createDefault());}
  @Override public ItemEntity createItemStackToDrop(ItemStack stack,boolean scatter,boolean thrower){var e=super.createItemStackToDrop(stack,scatter,thrower);if(e!=null)drops.add(new Drop(e,scatter,thrower));return e;}
 }
 static String stack(ItemStack i){return i.isEmpty()?"minecraft:air\t0\t0":BuiltInRegistries.ITEM.getKey(i.getItem())+"\t"+i.getCount()+"\t"+i.getDamageValue();}
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static Unsafe u;static Method setmode;static Field delay;static int id=0;
 static Probe newP(GameTestServer s,ServerLevel w)throws Exception{var p=new Probe(s,w,id++);p.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(p.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);p.setPos(8.5,112.,8.5);p.setYRot(73);p.setXRot(-29);return p;}
 static void row(PrintWriter out,String c,String stage,Probe p,AbstractContainerMenu m,int second,boolean activeSame){
  out.printf("H\t%s\t%s\t%d\t%.9g\t%d\t%b\t%b\t%b\t%d\t%d%n",c,stage,p.getInventory().getSelectedSlot(),p.getHealth(),p.drops.size(),p.isRemoved(),activeSame,p.containerMenu==p.inventoryMenu,((Sink)p.connection).packets,((Sink)p.connection).marked);
  for(int k:new int[]{0,1,2,9,40})out.printf("I\t%s\t%s\t%d\t%s%n",c,stage,k,stack(p.getInventory().getItem(k)));
  out.printf("M\t%s\t%s\tcarried\t%s%n",c,stage,stack(m.getCarried()));
  for(int k:new int[]{0,1,second})out.printf("M\t%s\t%s\t%d\t%s%n",c,stage,k,stack(m.getSlot(k).getItem()));
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);u=(Unsafe)uf.get(null);setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);delay=ItemEntity.class.getDeclaredField("pickupDelay");delay.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-held-container");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.FORGIVE_DEAD_PLAYERS,false,srv);
  var table=new BlockPos(9,112,8);w.setBlock(table,Blocks.CRAFTING_TABLE.defaultBlockState(),2);
  try(var out=new PrintWriter(a[0])){
   for(boolean external:new boolean[]{false,true})for(boolean keep:new boolean[]{false,true})for(long seed:new long[]{0,2641}){
    String c=(external?"table":"inventory")+"_"+keep+"_"+seed;w.getGameRules().set(GameRules.KEEP_INVENTORY,keep,srv);
    var old=newP(srv,w);old.getInventory().setItem(0,new ItemStack(Items.DIRT,3));old.getInventory().setItem(9,new ItemStack(Items.STONE,4));old.getInventory().setItem(40,new ItemStack(Items.BREAD,2));old.getInventory().setSelectedSlot(2);
    AbstractContainerMenu m=external?new CraftingMenu(1,old.getInventory(),ContainerLevelAccess.create(w,table)):old.inventoryMenu;old.containerMenu=m;
    int second=external?4:3;m.setCarried(new ItemStack(Items.APPLE,2));m.getSlot(1).set(new ItemStack(Items.OAK_PLANKS,2));m.getSlot(second).set(new ItemStack(Items.OAK_PLANKS,3));old.getRandom().setSeed(seed);
    row(out,c,"before",old,m,second,true);
    old.setHealth(0);old.die(w.damageSources().generic());row(out,c,"died",old,m,second,old.containerMenu==m);
    old.remove(Entity.RemovalReason.KILLED);row(out,c,"removed",old,m,second,old.containerMenu==m);
    int i=0;for(var d:old.drops){var e=d.item();out.printf("E\t%s\t%d\t%b\t%b\t%s\t%s\t%s\t%d%n",c,i++,d.scatter(),d.thrower(),stack(e.getItem()),vec(e.position()),vec(e.getDeltaMovement()),delay.getInt(e));e.discard();}
    var respawn=newP(srv,w);respawn.restoreFrom(old,false);row(out,c,"respawn",respawn,respawn.inventoryMenu,3,true);
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}