import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class IcePlacementOracle{
 static MethodAccess access=new MethodAccess();
 static class MethodAccess{java.lang.reflect.Method place;MethodAccess(){try{place=BlockItem.class.getDeclaredMethod("getPlacementState",BlockPlaceContext.class);place.setAccessible(true);}catch(Exception e){throw new RuntimeException(e);}}}
 static BlockState snow(int n){return Blocks.SNOW.defaultBlockState().setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.LAYERS,n);}
 static void set(ServerLevel w,BlockPos pos,BlockState st){w.setBlock(pos,st,2);}
 static void clear(ServerLevel w,BlockPos pos){for(int x=-2;x<=2;x++)for(int z=-2;z<=2;z++)for(int y=-2;y<=2;y++)set(w,pos.offset(x,y,z),Blocks.AIR.defaultBlockState());}
 static void sample(PrintWriter o,ServerLevel w,ServerPlayer p,BlockPos pos,Direction f,Item item,String group,int arg)throws Exception{
 var stack=new ItemStack(item,1);var hit=new BlockHitResult(Vec3.atCenterOf(pos).add(f.getStepX()*0.499,f.getStepY()*0.499,f.getStepZ()*0.499),f,pos,false);
 var ctx=new BlockPlaceContext(p,InteractionHand.MAIN_HAND,stack,hit);var state=ctx.canPlace()?(BlockState)access.place.invoke((BlockItem)item,ctx):null;
 var q=ctx.getClickedPos();o.printf("%s\t%d\t%s\t%b\t%d\t%d\t%d\t%b\t%s%n",group,arg,f,ctx.replacingClickedOnBlock(),q.getX()-pos.getX(),q.getY()-pos.getY(),q.getZ()-pos.getZ(),ctx.canPlace(),state==null?"none":RuntimeLightProfilesOracle.name(state));
 }
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("ice-placement");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());
 var pos=new BlockPos(8,101,8);
 try(var out=new PrintWriter(a[0])){
 for(int n=1;n<=8;n++)for(Direction f:Direction.values()){
 clear(w,pos);set(w,pos.below(),Blocks.STONE.defaultBlockState());if(f.getAxis().isHorizontal())set(w,pos.relative(f).below(),Blocks.STONE.defaultBlockState());set(w,pos,snow(n));sample(out,w,p,pos,f,Items.SNOW,"snow_clicked",n);sample(out,w,p,pos,f,Items.STONE,"stone_clicked_snow",n);
 }
 for(int n=1;n<=8;n++)for(Direction f:new Direction[]{Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP}){
 clear(w,pos);set(w,pos,Blocks.STONE.defaultBlockState());var target=pos.relative(f);set(w,target.below(),Blocks.STONE.defaultBlockState());set(w,target,snow(n));sample(out,w,p,pos,f,Items.SNOW,"snow_adjacent",n);
 }
 for(int n=0;n<5;n++)for(Direction f:Direction.values()){
 clear(w,pos);set(w,pos,Blocks.STONE.defaultBlockState());var q=pos.relative(f);var st=switch(n){case 0->Blocks.AIR.defaultBlockState();case 1->Blocks.WATER.defaultBlockState();case 2->Blocks.WATER.defaultBlockState().setValue(net.minecraft.world.level.block.LiquidBlock.LEVEL,3);case 3->Blocks.LAVA.defaultBlockState();default->Blocks.STONE.defaultBlockState();};set(w,q,st);sample(out,w,p,pos,f,Items.ICE_CRYSTAL,"crystal",n);
 }
 }
 System.exit(0);}
}

