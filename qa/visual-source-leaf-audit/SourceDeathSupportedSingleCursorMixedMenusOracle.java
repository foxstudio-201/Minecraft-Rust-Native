import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.entity.FurnaceBlockEntity;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.Entity;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.inventory.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import sun.misc.Unsafe;
public class SourceDeathSupportedSingleCursorMixedMenusOracle {
 static void menu(PrintWriter out,String c,String phase,String menu,AbstractContainerMenu m,int second){
  out.printf("M\t%s\t%s\t%s\tcarried\t%s%n",c,phase,menu,SourceDeathHeldContainerOracle.stack(m.getCarried()));
  for(int k:new int[]{0,1,second})out.printf("M\t%s\t%s\t%s\t%d\t%s%n",c,phase,menu,k,SourceDeathHeldContainerOracle.stack(m.getSlot(k).getItem()));
 }
 static void row(PrintWriter out,String c,String phase,SourceDeathHeldContainerOracle.Probe p,AbstractContainerMenu ext,int second,FurnaceBlockEntity furnace){
  out.printf("H\t%s\t%s\t%d\t%.9g\t%d\t%b\t%b%n",c,phase,p.getInventory().getSelectedSlot(),p.getHealth(),p.drops.size(),p.isRemoved(),p.containerMenu==p.inventoryMenu);
  for(int k:new int[]{0,1,2,9,40})out.printf("I\t%s\t%s\t%d\t%s%n",c,phase,k,SourceDeathHeldContainerOracle.stack(p.getInventory().getItem(k)));
  menu(out,c,phase,"inventory",p.inventoryMenu,3);menu(out,c,phase,"external",ext,second);
  if(furnace!=null)for(int k=0;k<3;k++)out.printf("F\t%s\t%s\t%d\t%s%n",c,phase,k,SourceDeathHeldContainerOracle.stack(furnace.getItem(k)));
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);SourceDeathHeldContainerOracle.u=(Unsafe)uf.get(null);
  SourceDeathHeldContainerOracle.setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);SourceDeathHeldContainerOracle.setmode.setAccessible(true);
  SourceDeathHeldContainerOracle.delay=ItemEntity.class.getDeclaredField("pickupDelay");SourceDeathHeldContainerOracle.delay.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-supported-single-cursor-mixed-menus");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.FORGIVE_DEAD_PLAYERS,false,srv);
  var tablePos=new BlockPos(9,112,8);w.setBlock(tablePos,Blocks.CRAFTING_TABLE.defaultBlockState(),2);var furnacePos=new BlockPos(7,112,8);w.setBlock(furnacePos,Blocks.FURNACE.defaultBlockState(),2);
  try(var out=new PrintWriter(a[0])){
   for(boolean furnaceCase:new boolean[]{false,true})for(boolean keep:new boolean[]{false,true})for(long seed:new long[]{0,2641}){
    String c=(furnaceCase?"furnace":"mixed_table")+"_"+keep+"_"+seed;w.getGameRules().set(GameRules.KEEP_INVENTORY,keep,srv);
    var old=SourceDeathHeldContainerOracle.newP(srv,w);old.getInventory().setItem(0,new ItemStack(Items.DIRT,3));old.getInventory().setItem(9,new ItemStack(Items.STONE,4));old.getInventory().setItem(40,new ItemStack(Items.BREAD,2));old.getInventory().setSelectedSlot(2);
    old.inventoryMenu.setCarried(ItemStack.EMPTY);old.inventoryMenu.getSlot(1).set(new ItemStack(Items.OAK_PLANKS,2));old.inventoryMenu.getSlot(3).set(new ItemStack(Items.OAK_PLANKS,3));
    FurnaceBlockEntity furnace=null;AbstractContainerMenu ext;int second;
    if(furnaceCase){furnace=(FurnaceBlockEntity)w.getBlockEntity(furnacePos);if(furnace==null)throw new AssertionError("genuine furnace missing");furnace.setItem(0,new ItemStack(Items.IRON_ORE,5));furnace.setItem(1,new ItemStack(Items.COAL,2));furnace.setItem(2,new ItemStack(Items.IRON_INGOT,3));ext=furnace.createMenu(1,old.getInventory(),old);second=2;}
    else{ext=new CraftingMenu(1,old.getInventory(),ContainerLevelAccess.create(w,tablePos));ext.getSlot(1).set(new ItemStack(Items.BIRCH_PLANKS,4));ext.getSlot(4).set(new ItemStack(Items.BIRCH_PLANKS,5));second=4;}
    ext.setCarried(new ItemStack(Items.APPLE,4));old.containerMenu=ext;old.getRandom().setSeed(seed);
    row(out,c,"before",old,ext,second,furnace);
    old.setHealth(0);old.die(w.damageSources().generic());row(out,c,"died",old,ext,second,furnace);
    old.remove(Entity.RemovalReason.KILLED);row(out,c,"removed",old,ext,second,furnace);
    int i=0;for(var d:old.drops){var e=d.item();out.printf("E\t%s\t%d\t%b\t%b\t%s\t%s\t%s\t%d%n",c,i++,d.scatter(),d.thrower(),SourceDeathHeldContainerOracle.stack(e.getItem()),SourceDeathHeldContainerOracle.vec(e.position()),SourceDeathHeldContainerOracle.vec(e.getDeltaMovement()),SourceDeathHeldContainerOracle.delay.getInt(e));e.discard();}
    int expected=(keep?0:3)+(furnaceCase?3:5);if(i!=expected)throw new AssertionError(c+" drops "+i+" want "+expected);
    long next=old.getRandom().nextLong();var rng=RandomSource.create(seed);int drawCount=old.drops.stream().mapToInt(d->d.scatter()?2:4).sum();for(int k=0;k<drawCount;k++)rng.nextFloat();boolean exact=next==rng.nextLong();out.printf("G\t%s\t%d\t%d\t%b%n",c,drawCount,next,exact);if(!exact)throw new AssertionError("source RNG");
    var respawn=SourceDeathHeldContainerOracle.newP(srv,w);respawn.restoreFrom(old,false);row(out,c,"respawn",respawn,ext,second,furnace);
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}