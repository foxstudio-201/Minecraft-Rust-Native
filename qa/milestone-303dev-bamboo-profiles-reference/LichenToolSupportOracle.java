import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import com.mojang.authlib.GameProfile;import net.minecraft.client.renderer.entity.state.ItemClusterRenderState;import java.nio.file.*;import java.util.*;import java.io.*;
public class LichenToolSupportOracle {
 static final Direction[] DIR={Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN};
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("lichen-tools");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var pos=new BlockPos(4,101,4);
 var m=MultifaceBlock.class.getDeclaredMethod("canAttachTo",BlockGetter.class,Direction.class,BlockPos.class,BlockState.class);m.setAccessible(true);
 var states=new ArrayList<BlockState>();for(String n:RuntimeLightProfilesOracle.NAMES)states.addAll(BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n)).getStateDefinition().getPossibleStates());states.sort(Comparator.comparing(RuntimeLightProfilesOracle::name));
 try(var out=new PrintWriter(a[0])){
 for(var st:states){var tool=new ItemStack(Items.SHEARS);out.printf("P\t%s\t%.9g\t%b\t%b",RuntimeLightProfilesOracle.name(st),tool.getDestroySpeed(st),tool.isCorrectToolForDrops(st),(!st.requiresCorrectToolForDrops()||tool.isCorrectToolForDrops(st)));
 for(var f:DIR)out.printf("\t%b",(boolean)m.invoke(null,EmptyBlockGetter.INSTANCE,f,pos,st));out.println();
 if(st.is(Blocks.GLOW_LICHEN))for(Item i:new Item[]{Items.AIR,Items.SHEARS,Items.IRON_PICKAXE}){var held=new ItemStack(i);boolean ok=!st.requiresCorrectToolForDrops()||held.isCorrectToolForDrops(st);var drops=ok?Block.getDrops(st,w,pos,null,p,held):List.<ItemStack>of();out.printf("T\t%d\t%s\t%.9g\t%b\t%b\t%d%n",Block.getId(st),BuiltInRegistries.ITEM.getKey(i),held.getDestroySpeed(st),held.isCorrectToolForDrops(st),ok,drops.size());for(var drop:drops)out.printf("D\t%s\t%d%n",BuiltInRegistries.ITEM.getKey(drop.getItem()),drop.getCount());}
 }
 for(Item i:new Item[]{Items.GLOW_LICHEN,Items.SHEARS}){var s=new ItemStack(i);out.printf("I\t%s\t%d\t%d\t%d%n",BuiltInRegistries.ITEM.getKey(i),s.getMaxStackSize(),s.getMaxDamage(),ItemClusterRenderState.getSeedForItemStack(s));}
 var shears=new ItemStack(Items.SHEARS);for(int i=0;i<shears.getMaxDamage();i++){shears.setDamageValue(i);out.printf("BAR\t%d\t%b\t%d\t%d%n",i,shears.isBarVisible(),shears.getBarWidth(),shears.getBarColor());}
 }
 System.exit(0);}
}










