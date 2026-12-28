import java.lang.reflect.*;
import java.util.*;
import net.minecraft.client.renderer.Octree;
import net.minecraft.client.renderer.chunk.SectionRenderDispatcher.RenderSection;
import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.core.*;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.level.levelgen.structure.BoundingBox;
import org.joml.Matrix4f;
import sun.misc.Unsafe;

public class SourceOctreeOrderingOracle {
    static final Unsafe U;
    static final Field NODE,BB;
    static {
        try {
            Field f=Unsafe.class.getDeclaredField("theUnsafe"); f.setAccessible(true); U=(Unsafe)f.get(null);
            NODE=RenderSection.class.getDeclaredField("sectionNode"); NODE.setAccessible(true);
            BB=RenderSection.class.getDeclaredField("bb"); BB.setAccessible(true);
        } catch(Exception e){throw new ExceptionInInitializerError(e);}
    }
    // Only these two fields are read by original Octree.add/visitNodes. No renderer or GPU is started.
    static RenderSection leaf(SectionPos p) throws Exception {
        RenderSection r=(RenderSection)U.allocateInstance(RenderSection.class);
        NODE.setLong(r,p.asLong());
        BlockPos b=p.origin();
        BB.set(r,new AABB(b.getX(),b.getY(),b.getZ(),b.getX()+16,b.getY()+16,b.getZ()+16));
        return r;
    }
    static List<Long> run(String name,int x,int y,int z, int radius, int worldSections,int minY, boolean reverse)throws Exception{
        SectionPos camera=SectionPos.of(x,y,z);
        Octree o=new Octree(camera,radius,worldSections,minY);
        ArrayList<SectionPos> positions=new ArrayList<>();
        for(int a=x-2;a<=x+2;a++) for(int b=minY/16;b<minY/16+worldSections;b++) for(int c=z-2;c<=z+2;c++)positions.add(SectionPos.of(a,b,c));
        if(reverse) Collections.reverse(positions);
        for(SectionPos p:positions) if(!o.add(leaf(p)))throw new AssertionError("duplicate insert "+p);
        Frustum f=new Frustum(new Matrix4f(),new Matrix4f().ortho(-2048f,2048f,-2048f,2048f,-2048f,2048f));
        BlockPos center=camera.center(); f.prepare(center.getX(),center.getY(),center.getZ());
        ArrayList<Long> order=new ArrayList<>();
        o.visitNodes((n,inside,depth,close)->{RenderSection r=n.getSection(); if(r!=null)order.add(r.getSectionNode());}, f,32);
        if(order.size()!=positions.size()||new HashSet<>(order).size()!=positions.size())throw new AssertionError("incomplete traversal "+name+" "+order.size());
        if(!reverse){
            System.out.printf("C\t%s\t%d\t%d\t%d\t%d\t%d\t%d%n",name,x,y,z,radius,worldSections,minY);
            for(int i=0;i<order.size();i++){long n=order.get(i);System.out.printf("L\t%s\t%d\t%d\t%d\t%d%n",name,i,SectionPos.x(n),SectionPos.y(n),SectionPos.z(n));}
        }
        return order;
    }
    public static void main(String[] ignored)throws Exception{
        for(int[] c:new int[][]{{-360,7,-376},{443,-1,212},{0,0,0},{0,7,0}}){
            String name=c[0]==-360?"pale":c[0]==443?"lush":c[1]==0?"center":"tie";
            if(!run(name,c[0],c[1],c[2],12,24,-64,false).equals(run(name,c[0],c[1],c[2],12,24,-64,true)))throw new AssertionError("insertion order");
        }
        int i=0;for(BlockPos p:BlockPos.betweenClosed(0,0,0,15,15,15))System.out.printf("B\t%d\t%d\t%d\t%d%n",i++,p.getX(),p.getY(),p.getZ());
        if(i!=4096)throw new AssertionError(i);
    }
}