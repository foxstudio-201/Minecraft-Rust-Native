import java.io.*;import java.nio.file.*;import java.util.*;import java.lang.reflect.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.level.chunk.status.ChunkStatus;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.item.*;import net.minecraft.world.level.material.*;import net.minecraft.world.phys.*;import net.minecraft.tags.FluidTags;
public class SourceItemFluidInteractionOracle{
 static final BlockPos O=new BlockPos(15,160,8);
 static void raw(ServerLevel w,BlockPos p,BlockState s){w.getChunk(p.getX()>>4,p.getZ()>>4).getSection(w.getSectionIndex(p.getY())).setBlockState(p.getX()&15,p.getY()&15,p.getZ()&15,s);}
 static BlockState water(int lv){return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,lv);}
 static BlockState lava(int lv){return Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,lv);}
 static String xyz(Vec3 v){return String.format(Locale.ROOT,"%.17g\t%.17g\t%.17g",v.x,v.y,v.z);}
 static void sample(PrintWriter out,String prefix,int id,ItemEntity p,Field fld,Vec3 v0)throws Exception{p.setDeltaMovement(v0);var f=new EntityFluidInteraction();fld.set(p,f);var box=p.getFluidInteractionBox();boolean inside=f.update(p,false);f.applyCurrentsTo(p);
 out.printf("%s\t%d\t%s\t%.17g\t%s\t%b\t%b\t%b\t%b\t%b\t%.17g\t%.17g\t%s\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",prefix,id,xyz(p.position()),p.getEyeY(),xyz(v0),inside,p.isInWater(),p.isInLava(),p.isEyeInFluid(FluidTags.WATER),p.isEyeInFluid(FluidTags.LAVA),p.getFluidHeight(FluidTags.WATER),p.getFluidHeight(FluidTags.LAVA),xyz(p.getDeltaMovement()),box.minX,box.minY,box.minZ,box.maxX,box.maxY,box.maxZ);}
 public static void main(String[]a)throws Exception{Locale.setDefault(Locale.ROOT);SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("synthetic-item-fluid-interaction");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);
 var p=new ItemEntity(w,15.5,160.2,8.5,new ItemStack(Items.APPLE));var fld=Entity.class.getDeclaredField("fluidInteraction");fld.setAccessible(true);
 int[] hosts={89,90,97,105,107,113,16004,16002,9077,9076,5473,5463,5533,5523,291,35886,10661,35830,35872,35687};
 try(var out=new PrintWriter(a[0])){int id=0;for(int code:hosts)for(int scene=0;scene<6;scene++)for(int point=0;point<4;point++)for(int speed=0;speed<2;speed++){
 var st=Block.stateById(code);var fs0=st.getFluidState();if(fs0.isEmpty())throw new AssertionError("dry "+code);var m=new LinkedHashMap<BlockPos,BlockState>();
 for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++)for(int z=-2;z<=2;z++){var q=O.offset(x,y,z);var s=y==-2?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState();if(x==0&&y==0&&z==0)s=st;
 if(scene==0&&x==1&&y==0&&z==0)s=fs0.is(Fluids.LAVA)?lava(4):water(4);
 if(scene==1&&x==1&&y==-1&&z==0)s=fs0.is(Fluids.LAVA)?lava(0):water(0);
 if(scene==2){if(x==0&&y==1&&z==0)s=Blocks.STONE.defaultBlockState();if(x==1&&y==0&&z==0)s=Blocks.OAK_FENCE.defaultBlockState();}
 if(scene==3&&x==0&&y==1&&z==0)s=fs0.is(Fluids.LAVA)?lava(0):water(0);
 if(scene>=4&&x==1&&y==0&&z==0)s=fs0.is(Fluids.LAVA)?water(2):lava(2);
 if(scene==5&&x==1&&y==0&&z==1)s=fs0.is(Fluids.LAVA)?water(5):lava(5);
 raw(w,q,s);m.put(q,s);}
 double h=fs0.getHeight(w,O);p.setPos(O.getX()+(point%2==0?.5:.95),O.getY()+(point<2?.02:h-.02),O.getZ()+.5);out.printf("C\t%d\t%d\t%d\t%d\t%d%n",id,code,scene,point,speed);
 sample(out,"I",id,p,fld,speed==0?Vec3.ZERO:new Vec3(.001,.01,-.001));
 for(var e:m.entrySet()){var fs=e.getValue().getFluidState();if(fs.isEmpty())continue;var q=e.getKey();out.printf("F\t%d\t%d\t%d\t%d\t%d\t%s\t%s\t%s\t%s%n",id,q.getX()-O.getX(),q.getY()-O.getY(),q.getZ()-O.getZ(),Block.getId(e.getValue()),BuiltInRegistries.FLUID.getKey(fs.getType()),fs.getHeight(w,q),fs.getHeightForCamera(w,q),xyz(fs.getFlow(w,q)));}
 id++;}
 out.printf("END\t%d%n",id); 
 // Discover an actual loaded FULL boundary with a missing immediate neighbour; never generate during the missing case.
 int cx=0,cz=0,dir=0;boolean found=false;int[][] dirs={{1,0},{-1,0},{0,1},{0,-1}};
 for(int z=-16;z<=16&&!found;z++)for(int x=-16;x<=16&&!found;x++){if(w.getChunk(x,z,ChunkStatus.FULL,false)==null)continue;for(int d=0;d<4;d++){var v=dirs[d];if(w.getChunk(x+v[0],z+v[1],ChunkStatus.FULL,false)==null){cx=x;cz=z;dir=d;found=true;break;}}}
 out.printf("L\t%b\t%d\t%d\t%d%n",found,cx,cz,dir);
 if(found){int[] v=dirs[dir];int x=cx*16+(v[0]>0?15:v[0]<0?0:8);int z=cz*16+(v[1]>0?15:v[1]<0?0:8);var q=new BlockPos(x,160,z);
 var ch=w.getChunk(cx,cz,ChunkStatus.FULL,false);ch.getSection(ch.getSectionIndex(160)).setBlockState(x&15,0,z&15,water(0));
 p.setPos(x+.5,160.02,z+.5);out.printf("A\t%d\t%d\t%d\t%b\t%d%n",x,160,z,w.getChunk(cx+v[0],cz+v[1],ChunkStatus.FULL,false)==null,Block.getId(w.getBlockState(q)));sample(out,"M",0,p,fld,Vec3.ZERO);out.printf("P\t%b%n",w.getChunk(cx+v[0],cz+v[1],ChunkStatus.FULL,false)==null);
 // Explicitly load neighbour only after the absent case, preserving the source water.
 w.getChunk(cx+v[0],cz+v[1]);out.printf("A\t%d\t%d\t%d\t%b\t%d%n",x,160,z,w.getChunk(cx+v[0],cz+v[1],ChunkStatus.FULL,false)==null,Block.getId(w.getBlockState(q)));sample(out,"M",1,p,fld,Vec3.ZERO);}
 }
 System.exit(0);}
}
