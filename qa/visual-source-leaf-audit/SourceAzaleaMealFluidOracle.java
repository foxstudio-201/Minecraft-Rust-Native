import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import java.nio.file.*;import java.util.*;import java.io.*;
public class SourceAzaleaMealFluidOracle {
 static BlockState initial(BlockPos q,BlockPos p,int scene,boolean flower){
  int x=q.getX()-p.getX(),y=q.getY()-p.getY(),z=q.getZ()-p.getZ();
  if(y==-1)return (x==0&&z==0?switch(scene){case 6->Blocks.ROOTED_DIRT;case 7->Blocks.MOSS_BLOCK;case 10->Blocks.STONE;default->Blocks.GRASS_BLOCK;}:Blocks.GRASS_BLOCK).defaultBlockState();
  if(x==0&&z==0&&y==0)return (flower?Blocks.FLOWERING_AZALEA:Blocks.AZALEA).defaultBlockState();
  if(x==0&&z==0&&y==1&&scene==1)return Blocks.STONE.defaultBlockState();
  if(x==0&&z==0&&y==3&&scene==2)return Blocks.STONE.defaultBlockState();
  if(x==0&&z==0&&y==1&&scene==3)return Blocks.WATER.defaultBlockState();
  if(x==0&&z==0&&y==1&&scene==4)return Blocks.LAVA.defaultBlockState();
  if(x==1&&z==0&&y==4&&scene==5)return Blocks.WATER.defaultBlockState();if(x==0&&z==0&&y==1&&scene==12)return Blocks.OAK_SLAB.defaultBlockState().setValue(SlabBlock.WATERLOGGED,true);if(x==1&&z==0&&y==4&&scene==13)return Blocks.OAK_LEAVES.defaultBlockState().setValue(LeavesBlock.WATERLOGGED,true).setValue(LeavesBlock.PERSISTENT,false);if(x==1&&z==0&&y==4&&scene==14)return Blocks.OAK_LEAVES.defaultBlockState().setValue(LeavesBlock.WATERLOGGED,true).setValue(LeavesBlock.PERSISTENT,true);if(x==1&&z==0&&y==4&&scene==15)return Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL,1);
  return Blocks.AIR.defaultBlockState();
 }
 public static void main(String[] args){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("isolated-azalea-meal-fluid");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();var min=net.minecraft.world.level.block.grower.TreeGrower.AZALEA.getMinimumHeight(w).orElseThrow();
  for(int cx=-1;cx<=2;cx++)for(int cz=-1;cz<=1;cz++)w.getChunk(cx,cz);
  int total=0,acceptedCount=0,chanceCount=0,changedCount=0,wet=0;
  try(var out=new PrintWriter(args[0])){out.printf("K\t%d\t%d\t%d%n",min,w.getMinY(),w.getMaxY());
   for(boolean flower:new boolean[]{false,true})for(int scene=12;scene<16;scene++)for(int ss=0;ss<12;ss++){
    var p=new BlockPos(15,scene==8?w.getMaxY()-min-3:scene==9?w.getMaxY()-min-2:scene==11?w.getMaxY()-min-1:111,8);int end=java.lang.Math.min(20,w.getMaxY()-p.getY());long seed=ss<4?(long)ss*17-31:0x9E3779B97F4A7C15L*ss+2641L;
    for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=-1;dy<=end;dy++){var q=p.offset(dx,dy,dz);var target=initial(q,p,scene,flower);if(!w.getBlockState(q).equals(target))w.setBlock(q,target,2|16|32);}
    var st=w.getBlockState(p);boolean survive=st.canSurvive(w,p);var block=(AzaleaBlock)st.getBlock();boolean valid=block.isValidBonemealTarget(w,p,st,BonemealSource.INTERACTION);
    w.getRandom().setSeed(seed);float probe=w.getRandom().nextFloat();
    w.getRandom().setSeed(seed);boolean chance=valid&&block.isBonemealSuccess(w,w.getRandom(),p,st,BonemealSource.INTERACTION);
    w.getRandom().setSeed(seed);var stack=new ItemStack(Items.BONE_MEAL,5);boolean accepted=BoneMealItem.growCrop(stack,w,p);long next=w.getRandom().nextLong();
    var changes=new LinkedHashMap<BlockPos,BlockState>();int localWet=0;
    for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=-1;dy<=end;dy++){var q=p.offset(dx,dy,dz);var a=initial(q,p,scene,flower);var b=w.getBlockState(q);if(!a.equals(b)){changes.put(q,b);if(b.toString().contains("leaves")&&b.toString().contains("waterlogged=true"))localWet++;}}
    if(accepted!=valid||stack.getCount()!=(accepted?4:5))throw new AssertionError("valid/source consumption mismatch");
    out.printf(Locale.ROOT,"F\t%b\t%d\t%d\t%d\t%b\t%b\t%.9g\t%b\t%b\t%d\t%d\t%d\t%d%n",flower,scene,p.getY(),seed,survive,valid,probe,chance,accepted,stack.getCount(),next,changes.size(),localWet);
    for(var e:changes.entrySet()){var q=e.getKey().subtract(p);out.printf("B\t%d\t%d\t%d\t%s%n",q.getX(),q.getY(),q.getZ(),e.getValue());}
    total++;if(accepted)acceptedCount++;if(chance)chanceCount++;changedCount+=changes.size();wet+=localWet;
   }
  }
  System.out.printf("actual_original_AzaleaBlock_BoneMealItem_growCrop cases=%d accepted=%d chance=%d changed=%d waterlogged_leaves=%d minimum=%d%n",total,acceptedCount,chanceCount,changedCount,wet,min);
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}